use std::{
    collections::HashMap,
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
};
use veyra::Color;
pub use veyra::Region;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(usize);
pub struct Texture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u32>,
}
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub texture: TextureId,
    pub region: Region,
    pub pivot: (i32, i32),
}
/// Immutable decoded RGBA textures, loaded once and addressed by cheap handles.
pub struct AssetStore {
    root: PathBuf,
    paths: HashMap<PathBuf, TextureId>,
    textures: Vec<Texture>,
}
impl AssetStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            paths: HashMap::new(),
            textures: Vec::new(),
        }
    }
    pub fn load(&mut self, relative: impl AsRef<Path>) -> Result<TextureId, String> {
        let path = self.root.join(relative);
        let canonical = path.canonicalize().map_err(|e| {
            format!(
                "Cannot open sprite {}: {e}. Use --assets <sprites directory>.",
                path.display()
            )
        })?;
        if let Some(id) = self.paths.get(&canonical) {
            return Ok(*id);
        }
        let texture = decode_png(&canonical)
            .map_err(|e| format!("Cannot decode {}: {e}", canonical.display()))?;
        let id = TextureId(self.textures.len());
        self.textures.push(texture);
        self.paths.insert(canonical, id);
        Ok(id)
    }
    pub fn texture(&self, id: TextureId) -> &Texture {
        &self.textures[id.0]
    }
    pub fn len(&self) -> usize {
        self.textures.len()
    }
    pub fn is_empty(&self) -> bool {
        self.textures.is_empty()
    }
    pub fn sprite(
        &self,
        texture: TextureId,
        region: Region,
        pivot: (i32, i32),
    ) -> Result<Sprite, String> {
        let image = self.texture(texture);
        if region.width == 0
            || region.height == 0
            || region
                .x
                .checked_add(region.width)
                .is_none_or(|x| x > image.width)
            || region
                .y
                .checked_add(region.height)
                .is_none_or(|y| y > image.height)
        {
            return Err(format!(
                "Sprite region {region:?} exceeds {}x{} texture",
                image.width, image.height
            ));
        }
        Ok(Sprite {
            texture,
            region,
            pivot,
        })
    }
}
fn decode_png(path: &Path) -> Result<Texture, Box<dyn std::error::Error>> {
    let mut decoder = png::Decoder::new(BufReader::new(File::open(path)?));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let size = reader.output_buffer_size().ok_or("PNG is too large")?;
    if size > 64 * 1024 * 1024 {
        return Err("Texture exceeds the example's 64 MiB limit".into());
    }
    let mut data = vec![0; size];
    let info = reader.next_frame(&mut data)?;
    let channels = info.color_type.samples();
    let mut pixels = Vec::with_capacity(info.width as usize * info.height as usize);
    for p in data[..info.buffer_size()].chunks_exact(channels) {
        let (r, g, b, a) = match info.color_type {
            png::ColorType::Rgba => (p[0], p[1], p[2], p[3]),
            png::ColorType::Rgb => (p[0], p[1], p[2], 255),
            png::ColorType::Grayscale => (p[0], p[0], p[0], 255),
            png::ColorType::GrayscaleAlpha => (p[0], p[0], p[0], p[1]),
            png::ColorType::Indexed => return Err("PNG palette was not expanded".into()),
        };
        pixels.push(Color::rgba(r, g, b, a).to_argb_u32());
    }
    Ok(Texture {
        width: info.width as usize,
        height: info.height as usize,
        pixels,
    })
}
/// A checked regular grid over a texture; coordinates are cells, not pixels.
pub struct Atlas {
    texture: TextureId,
    cell: (usize, usize),
    columns: usize,
    rows: usize,
    pivot: (i32, i32),
}
impl Atlas {
    pub fn new(
        store: &AssetStore,
        texture: TextureId,
        cell: (usize, usize),
        pivot: (i32, i32),
    ) -> Result<Self, String> {
        let t = store.texture(texture);
        if cell.0 == 0
            || cell.1 == 0
            || !t.width.is_multiple_of(cell.0)
            || !t.height.is_multiple_of(cell.1)
        {
            return Err("Atlas cell size must divide texture dimensions".into());
        }
        Ok(Self {
            texture,
            cell,
            columns: t.width / cell.0,
            rows: t.height / cell.1,
            pivot,
        })
    }
    pub fn sprite(&self, store: &AssetStore, col: usize, row: usize) -> Result<Sprite, String> {
        if col >= self.columns || row >= self.rows {
            return Err(format!(
                "Atlas cell ({col},{row}) is outside {}x{} grid",
                self.columns, self.rows
            ));
        }
        store.sprite(
            self.texture,
            Region::new(
                col * self.cell.0,
                row * self.cell.1,
                self.cell.0,
                self.cell.1,
            ),
            self.pivot,
        )
    }
    pub fn row(&self, store: &AssetStore, row: usize, count: usize) -> Result<Vec<Sprite>, String> {
        (0..count).map(|col| self.sprite(store, col, row)).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_cache_and_regions_are_checked() {
        let mut store = AssetStore::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
        let a = store.load("Tilesets/Grass_free.png").unwrap();
        let b = store.load("Tilesets/./Grass_free.png").unwrap();
        assert_eq!(a, b);
        assert_eq!(store.len(), 1);
        let atlas = Atlas::new(&store, a, (16, 16), (0, 0)).unwrap();
        assert!(atlas.sprite(&store, 8, 0).is_ok());
        assert!(atlas.sprite(&store, 9, 0).is_err());
        assert!(Atlas::new(&store, a, (17, 16), (0, 0)).is_err());
        assert!(
            store
                .load("missing.png")
                .unwrap_err()
                .contains("missing.png")
        );
    }
    #[test]
    fn rgba_alpha_is_preserved() {
        let mut store = AssetStore::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
        let id = store.load("Character/Boy/Idle/idle_down.png").unwrap();
        let t = store.texture(id);
        assert_eq!(t.pixels[0] >> 24, 0);
        assert!(t.pixels.iter().any(|p| p >> 24 == 255));
    }
}
