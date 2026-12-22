//! Clover Valley pack layout. Pixel coordinates belong here, never in the renderer.
use std::path::Path;
use veyra::{Animation, AssetStore, PlaybackMode, Region, Sprite};
pub struct Catalog {
    pub store: AssetStore,
    pub grass: Vec<Sprite>,
    pub paths: Vec<Sprite>,
    pub water: Vec<Sprite>,
    pub glint: Animation,
    pub fences: Vec<Sprite>,
    pub trees: Vec<Sprite>,
    pub houses: Vec<Sprite>,
    pub decor: Vec<Sprite>,
    pub objects: Vec<Sprite>,
    pub crops: Vec<Sprite>,
    pub seeds: [Sprite; 3],
    pub growth: [Vec<Sprite>; 3],
    pub herb: Sprite,
    pub fish: Vec<Sprite>,
    pub crystal: Sprite,
    pub portrait: Sprite,
    pub mining: Vec<Animation>,
    pub chest: Animation,
    pub player: Vec<Animation>,
    pub pig: Animation,
    pub sheep: Animation,
    pub slime: Animation,
}
fn region(
    store: &mut AssetStore,
    path: &str,
    r: (usize, usize, usize, usize),
    pivot: (i32, i32),
) -> Result<Sprite, String> {
    let id = store.load(path)?;
    store.sprite(id, Region::new(r.0, r.1, r.2, r.3), pivot)
}
impl Catalog {
    pub fn load(root: &Path) -> Result<Self, String> {
        let mut store = AssetStore::new(root);
        let grass = store
            .load_atlas("Tilesets/Grass_free.png", (16, 16), (0, 0))?
            .row(&store, 0, 9)?;
        let path = store.load_atlas("Tilesets/Path_spring.png", (16, 16), (0, 0))?;
        let mut paths = Vec::new();
        for row in [0, 2, 3] {
            for col in [8, 10, 11] {
                paths.push(path.sprite(&store, col, row)?);
            }
        }
        paths[4] = path.sprite(&store, 9, 2)?;
        let w = store.load_atlas("Tilesets/Water_free.png", (16, 16), (0, 0))?;
        let mut water = Vec::new();
        for row in 0..3 {
            water.extend(w.row(&store, row, 3)?);
        }
        // A small transparent reflection strip, shared by every animated water cell.
        let mut strip = veyra::Canvas::new(8 * 16, 16);
        for (i, width) in [0., 1., 3., 5., 3., 1., 0., 0.].into_iter().enumerate() {
            let x = (i * 16 + 8) as f32;
            strip.fill_rect(x - width, 8., width * 2., 1., veyra::Color::WHITE);
            if width > 2. {
                strip.fill_rect(x - 3., 10., width, 1., veyra::Color::WHITE);
            }
        }
        let id = store.insert_texture(veyra::Texture {
            width: strip.width,
            height: strip.height,
            pixels: strip
                .pixels
                .into_iter()
                .map(|rgb| if rgb == 0 { 0 } else { 0xb0ffffff })
                .collect(),
        });
        let atlas = veyra::Atlas::new(&store, id, (16, 16), (0, 0))?;
        let glint = Animation::new(atlas.row(&store, 0, 8)?, 4.)?;
        let f = store.load_atlas("Tilesets/Fences.png", (16, 16), (8, 14))?;
        let mut fences = Vec::new();
        for row in 0..4 {
            fences.extend(f.row(&store, row, 4)?);
        }
        let mut trees = Vec::new();
        for x in [64, 144, 192] {
            trees.push(region(
                &mut store,
                "Enviroment/Trees/Trees_free.png",
                (x, 16, 48, 64),
                (24, 62),
            )?);
        }
        let mut houses = Vec::new();
        for r in [(24, 16, 64, 80), (104, 16, 64, 80), (56, 112, 80, 112)] {
            houses.push(region(
                &mut store,
                "Buildings/Pre-made/premade-buildings_free.png",
                r,
                (r.2 as i32 / 2, r.3 as i32 - 5),
            )?);
        }
        let d = store.load_atlas("Enviroment/Decor/Natural_Decor_free.png", (16, 16), (8, 14))?;
        let mut decor = Vec::new();
        for row in 0..5 {
            decor.push(d.sprite(&store, 0, row)?);
        }
        let o = store.load_atlas("Enviroment/Objects/Objects_free.png", (16, 16), (8, 14))?;
        let objects = vec![o.sprite(&store, 2, 1)?, o.sprite(&store, 3, 1)?];
        let crop_sheet = store.load_atlas("Enviroment/Crops/Crops_free.png", (16, 16), (8, 14))?;
        let crops = vec![
            crop_sheet.sprite(&store, 8, 1)?,
            crop_sheet.sprite(&store, 8, 3)?,
            crop_sheet.sprite(&store, 20, 1)?,
        ];
        let seeds = [
            crop_sheet.sprite(&store, 1, 1)?,
            crop_sheet.sprite(&store, 1, 3)?,
            crop_sheet.sprite(&store, 13, 1)?,
        ];
        let stages = |row| {
            (2..=6)
                .map(|col| crop_sheet.sprite(&store, col, row))
                .collect::<Result<Vec<_>, String>>()
        };
        let [carrots, cauliflower] = [stages(1)?, stages(3)?];
        let vines = store.load_atlas("Enviroment/Crops/Crops_free.png", (16, 32), (8, 30))?;
        let growth = [
            carrots,
            cauliflower,
            (14..=17)
                .map(|col| vines.sprite(&store, col, 0))
                .collect::<Result<Vec<_>, String>>()?,
        ];
        let forage = store.load_atlas("Enviroment/Forage/forage_free.png", (16, 16), (8, 14))?;
        let fish = store
            .load_atlas("Items/Fish_free.png", (16, 16), (8, 8))?
            .row(&store, 0, 6)?[2..6]
            .to_vec();
        let herb = forage.sprite(&store, 3, 0)?;
        let crystal = forage.sprite(&store, 1, 0)?;
        let portrait = region(
            &mut store,
            "Character/Portraits/portraits_free.png",
            (16, 16, 32, 32),
            (16, 32),
        )?;
        let mut mining = Vec::new();
        for direction in ["down", "up", "side"] {
            let path = format!("Character/Boy/Minning/minning_{direction}.png");
            let atlas = store.load_atlas(&path, (64, 64), (32, 40))?;
            mining
                .push(Animation::new(atlas.row(&store, 0, 7)?, 10.)?.with_mode(PlaybackMode::Once));
        }
        let chest = store
            .load_atlas("Enviroment/Objects/Chest-Sheet.png", (16, 32), (8, 30))?
            .row(&store, 0, 5)?;
        let chest = Animation::once(chest, 6.)?;
        let mut player = Vec::new();
        for (action, speed) in [("Idle", 5.), ("Walk", 9.), ("Run", 12.)] {
            for direction in ["down", "up", "side"] {
                let file = format!(
                    "Character/Boy/{action}/{}_{direction}.png",
                    action.to_lowercase()
                );
                let a = store.load_atlas(&file, (64, 64), (32, 40))?;
                player.push(Animation::new(a.row(&store, 0, 6)?, speed)?);
            }
        }
        let a = store.load_atlas("Animals/Pig/Pig-Sheet.png", (64, 64), (32, 49))?;
        let pig = Animation::new(a.row(&store, 4, 6)?, 6.)?;
        let a = store.load_atlas("Animals/Sheep/Sheep-Sheet.png", (64, 64), (32, 49))?;
        let sheep = Animation::new(a.row(&store, 2, 6)?, 5.)?;
        let a = store.load_atlas("Enemies/Slime/Slime-Idle-Sheet.png", (64, 64), (32, 43))?;
        let slime = Animation::new(a.row(&store, 0, 3)?, 5.)?;
        Ok(Self {
            store,
            grass,
            paths,
            water,
            glint,
            fences,
            trees,
            houses,
            decor,
            objects,
            crops,
            seeds,
            growth,
            herb,
            fish,
            crystal,
            portrait,
            mining,
            chest,
            player,
            pig,
            sheep,
            slime,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_manifest_loads_all_regions() {
        let c = Catalog::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap();
        assert_eq!(c.player.len(), 9);
        assert_eq!(c.water.len(), 9);
        assert!(c.store.len() > 15);
    }
}
