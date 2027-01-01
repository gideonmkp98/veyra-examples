mod walker;

use std::path::Path;
use veyra::{
    AssetStore, Color, DirectionalLight3D, GltfModel, Input, Key, Lighting3D, Material3D, MeshData,
    MeshDraw, MeshError, MeshId, MeshStore, MouseButton, Pass3D, RenderBackend, RenderFrame,
    RenderGame, Transform3D, Vec2, Vec3, Vertex3D, WindowConfig, import_gltf, import_gltf_bytes,
    run_render_game,
};

use walker::{COTTAGE, PINES, PODIUM, POND, View, Walker};

const WIDTH: usize = 4;
const DEPTH: usize = 3;
const SOIL: u32 = 0x805241;

#[derive(Clone, Copy)]
enum Crop {
    Turnip,
    Pumpkin,
}

impl Crop {
    fn name(self) -> &'static str {
        match self {
            Self::Turnip => "Raap",
            Self::Pumpkin => "Pompoen",
        }
    }

    fn seconds(self) -> f32 {
        match self {
            Self::Turnip => 6.0,
            Self::Pumpkin => 11.0,
        }
    }
}

#[derive(Clone, Copy)]
struct Plant {
    crop: Crop,
    age: f32,
}

impl Plant {
    fn growth(self) -> f32 {
        (self.age / self.crop.seconds()).clamp(0.0, 1.0)
    }
}

struct Garden {
    plots: [[Option<Plant>; WIDTH]; DEPTH],
    column: usize,
    row: usize,
    seed: Crop,
    harvested: usize,
    message: &'static str,
}

impl Garden {
    fn new() -> Self {
        Self {
            plots: [[None; WIDTH]; DEPTH],
            column: 0,
            row: 0,
            seed: Crop::Turnip,
            harvested: 0,
            message: "Kies een vak en plant je eerste zaadje.",
        }
    }

    fn advance(&mut self, dt: f32) {
        for plant in self.plots.iter_mut().flatten().flatten() {
            plant.age = (plant.age + dt).min(plant.crop.seconds());
        }
    }

    fn interact(&mut self) {
        let plot = &mut self.plots[self.row][self.column];
        match plot {
            None => {
                *plot = Some(Plant {
                    crop: self.seed,
                    age: 0.0,
                });
                self.message = "Geplant. Je kunt ondertussen andere vakken vullen.";
            }
            Some(plant) if plant.growth() >= 1.0 => {
                self.harvested += 1;
                *plot = None;
                self.message = "Geoogst! Dit vak is weer vrij.";
            }
            Some(_) => self.message = "Dit gewas heeft nog even nodig.",
        }
    }
}

fn plot_center(column: usize, row: usize) -> Vec3 {
    Vec3::new(column as f32 * 1.35 - 2.0, 0.0, row as f32 * 1.35 - 0.4)
}

struct Farm {
    garden: Garden,
    meshes: MeshStore,
    assets: AssetStore,
    cube: MeshId,
    facet: MeshId,
    scenery: Vec<MeshDraw>,
    model: Option<GltfModel>,
    cottage: GltfModel,
    pine: GltfModel,
    turnip: GltfModel,
    pumpkin: GltfModel,
    light: Lighting3D,
    walker: Walker,
}

fn piece(mesh: MeshId, position: Vec3, scale: Vec3, color: u32) -> MeshDraw {
    MeshDraw::new(
        mesh,
        Transform3D::from_translation(position).with_scale(scale),
        Material3D::from_color(Color::hex(color)),
    )
}

fn facets() -> Result<MeshData, MeshError> {
    let ring = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    let mut vertices = Vec::new();
    for i in 0..ring.len() {
        let a = ring[i];
        let b = ring[(i + 1) % ring.len()];
        for [p, q, r] in [[Vec3::UP, b, a], [-Vec3::UP, a, b]] {
            let normal = (q - p).cross(r - p).normalized();
            vertices.extend([p, q, r].map(|v| Vertex3D::new(v, normal, Vec2::ZERO)));
        }
    }
    let indices = (0..vertices.len() as u32).collect();
    MeshData::new(vertices, indices)
}

impl Farm {
    fn new(path: Option<&Path>) -> Result<Self, Box<dyn std::error::Error>> {
        let mut meshes = MeshStore::new();
        let mut assets = AssetStore::default();
        let model = path
            .map(|path| import_gltf(path, &mut meshes, &mut assets))
            .transpose()?;
        let mut load = |bytes| import_gltf_bytes(bytes, &mut meshes, &mut assets);
        let cottage = load(include_bytes!("../assets/sculta/cottage.glb"))?;
        let pine = load(include_bytes!("../assets/sculta/pine.glb"))?;
        let turnip = load(include_bytes!("../assets/sculta/turnip.glb"))?;
        let pumpkin = load(include_bytes!("../assets/sculta/pumpkin.glb"))?;
        let cube = meshes.insert_cube(Vec3::ONE)?;
        let facet = meshes.insert(facets()?)?;
        let mut scenery = Vec::new();
        let mut block = |x, y, z, w, h, d, color| {
            scenery.push(piece(cube, Vec3::new(x, y, z), Vec3::new(w, h, d), color));
        };
        block(0.0, -0.55, 0.0, 11.4, 1.0, 9.0, 0x788D56);
        block(0.0, -0.11, 0.0, 11.5, 0.18, 9.1, 0xA6BC75);
        block(-3.55, 0.0, 0.9, 0.95, 0.07, 6.4, 0xE2C69B);
        block(-1.0, 0.0, 3.65, 6.0, 0.07, 0.8, 0xE2C69B);
        block(POND.x, POND.y, POND.z, 1.7, 0.07, 2.6, 0x7EBBB9);
        block(PODIUM.x, PODIUM.y, PODIUM.z, 1.4, 0.32, 1.4, 0xD5B28D);
        for i in 0..7 {
            block(
                -4.8 + i as f32 * 1.6,
                0.37,
                -3.8,
                0.14,
                0.74,
                0.14,
                0xDDB990,
            );
        }
        for y in [0.26, 0.54] {
            block(0.0, y, -3.8, 9.65, 0.11, 0.09, 0xC79C76);
        }
        for i in 0..12 {
            let x = -2.45 + (i % 6) as f32 * 0.85;
            let z = if i < 6 { 3.1 } else { -1.45 };
            scenery.push(piece(
                facet,
                Vec3::new(x, 0.21, z),
                Vec3::new(0.09, 0.13, 0.09),
                [0xEBA482, 0xE6C26B, 0xDDA4C7][i % 3],
            ));
        }
        let light = Lighting3D::new(Color::hex(0xF8E8D2), 0.55).with_directional(Some(
            DirectionalLight3D::new(Vec3::new(-0.45, -1.0, -0.6), Color::hex(0xFFF1D6), 0.66),
        ));
        Ok(Self {
            garden: Garden::new(),
            meshes,
            assets,
            cube,
            facet,
            scenery,
            model,
            cottage,
            pine,
            turnip,
            pumpkin,
            light,
            walker: Walker::new(),
        })
    }

    fn draw_model(
        &self,
        pass: &mut Pass3D<'_>,
        model: &GltfModel,
        position: Vec3,
    ) -> Result<(), MeshError> {
        pass.draw_gltf_model(
            &self.meshes,
            Some(&self.assets),
            model,
            Transform3D::from_translation(position),
        )
    }

    fn target_plot(&self) -> Option<(usize, usize)> {
        if self.walker.view == View::Overview {
            return Some((self.garden.column, self.garden.row));
        }
        let mut nearest = None;
        let mut distance = 1.2;
        for row in 0..DEPTH {
            for column in 0..WIDTH {
                let candidate = (plot_center(column, row) - self.walker.position).length();
                if candidate < distance {
                    distance = candidate;
                    nearest = Some((column, row));
                }
            }
        }
        nearest
    }
    fn draw_world(&self, pass: &mut Pass3D<'_>) -> Result<(), MeshError> {
        pass.set_lighting(&self.light);
        pass.draw_meshes(&self.meshes, None, &self.scenery)?;
        self.draw_model(pass, &self.cottage, COTTAGE)?;
        for position in PINES {
            self.draw_model(pass, &self.pine, position)?;
        }
        let selected_plot = self.target_plot();
        let player = self.walker.position;
        if self.walker.view != View::First
            && (self.walker.camera().position - player - Vec3::UP * 1.36).length() > 0.55
        {
            let avatar = [
                piece(
                    self.cube,
                    player + Vec3::UP * 0.55,
                    Vec3::new(0.39, 0.66, 0.30),
                    0x4B8273,
                ),
                piece(
                    self.cube,
                    player + Vec3::UP * 0.19,
                    Vec3::new(0.32, 0.30, 0.29),
                    0x664A38,
                ),
                piece(
                    self.facet,
                    player + Vec3::UP * 1.03,
                    Vec3::new(0.22, 0.25, 0.22),
                    0xE6BA96,
                ),
                piece(
                    self.cube,
                    player + Vec3::UP * 1.19,
                    Vec3::new(0.54, 0.08, 0.47),
                    0xD6A75F,
                ),
                piece(
                    self.cube,
                    player + Vec3::UP * 1.29,
                    Vec3::new(0.29, 0.17, 0.28),
                    0xC59453,
                ),
            ];
            pass.draw_meshes(&self.meshes, None, &avatar)?;
        }
        for (row, plots) in self.garden.plots.iter().enumerate() {
            for (column, plant) in plots.iter().enumerate() {
                let center = plot_center(column, row);
                let selected = selected_plot == Some((column, row));
                let rim = piece(
                    self.cube,
                    center + Vec3::UP * 0.07,
                    Vec3::new(1.2, 0.15, 1.2),
                    if selected { 0xFFE293 } else { 0xAE7954 },
                );
                let soil = piece(
                    self.cube,
                    center + Vec3::UP * 0.15,
                    Vec3::new(1.02, 0.1, 1.02),
                    SOIL,
                );
                pass.draw_meshes(&self.meshes, None, &[rim, soil])?;
                if let Some(plant) = plant {
                    let growth = plant.growth();
                    if growth >= 1.0 {
                        let model = match plant.crop {
                            Crop::Turnip => &self.turnip,
                            Crop::Pumpkin => &self.pumpkin,
                        };
                        self.draw_model(pass, model, center + Vec3::UP * 0.2)?;
                        continue;
                    }
                    let stem = 0.14 + growth * 0.46;
                    let leafy = 0.08 + growth * 0.16;
                    let fruit = 0.09 + growth * 0.25;
                    let mut parts = vec![
                        piece(
                            self.cube,
                            center + Vec3::UP * (0.19 + stem * 0.5),
                            Vec3::new(0.065, stem, 0.065),
                            0x589757,
                        ),
                        piece(
                            self.facet,
                            center + Vec3::new(-leafy, 0.17 + stem, 0.0),
                            Vec3::new(leafy, leafy * 0.46, leafy * 0.64),
                            0x81B76D,
                        ),
                        piece(
                            self.facet,
                            center + Vec3::new(leafy, 0.23 + stem, 0.0),
                            Vec3::new(leafy, leafy * 0.48, leafy * 0.64),
                            0x9AC36A,
                        ),
                    ];
                    if growth >= 0.35 {
                        parts.push(piece(
                            self.facet,
                            center + Vec3::UP * (0.2 + fruit * 0.7),
                            Vec3::new(fruit, fruit * 0.72, fruit),
                            0xB6B765,
                        ));
                    }
                    pass.draw_meshes(&self.meshes, None, &parts)?;
                }
            }
        }
        if let Some(model) = &self.model {
            self.draw_model(pass, model, PODIUM + Vec3::UP * 0.16)?;
        }
        Ok(())
    }
}

impl RenderGame for Farm {
    fn update(&mut self, dt: f32, input: &Input) {
        self.garden.advance(dt);
        let pressed = |key| input.is_key_just_pressed(key);
        if pressed(Key::V) {
            self.walker.view = self.walker.view.next();
        }
        if self.walker.view == View::Overview {
            if pressed(Key::Left) || pressed(Key::A) {
                self.garden.column = self.garden.column.saturating_sub(1);
            }
            if pressed(Key::Right) || pressed(Key::D) {
                self.garden.column = (self.garden.column + 1).min(WIDTH - 1);
            }
            if pressed(Key::Up) || pressed(Key::W) {
                self.garden.row = self.garden.row.saturating_sub(1);
            }
            if pressed(Key::Down) || pressed(Key::S) {
                self.garden.row = (self.garden.row + 1).min(DEPTH - 1);
            }
        } else {
            let down = |key| i32::from(input.is_key_down(key)) as f32;
            let turn = down(Key::Right) - down(Key::Left);
            let tilt = down(Key::Up) - down(Key::Down);
            let mouse = if input.is_mouse_down(MouseButton::Right) {
                input.mouse_delta() * 0.004
            } else {
                Vec2::ZERO
            };
            self.walker
                .look(turn * dt * 1.8 + mouse.x, tilt * dt * 1.4 - mouse.y);
            self.walker
                .walk(down(Key::W) - down(Key::S), down(Key::D) - down(Key::A), dt);
        }
        if pressed(Key::Digit1) {
            self.garden.seed = Crop::Turnip;
        }
        if pressed(Key::Digit2) {
            self.garden.seed = Crop::Pumpkin;
        }
        if pressed(Key::Space) {
            if let Some((column, row)) = self.target_plot() {
                self.garden.column = column;
                self.garden.row = row;
                self.garden.interact();
            } else {
                self.garden.message = "Loop dichter naar een plantvak.";
            }
        }
    }
    fn render(&mut self, frame: &mut RenderFrame<'_>) {
        let result = frame.render_3d(&self.walker.camera(), |pass| self.draw_world(pass));
        let error = match result {
            Err(error) => Some(error.to_string()),
            Ok(Err(error)) => Some(error.to_string()),
            Ok(Ok(())) => None,
        };
        let target = self.target_plot();
        let status = match target.and_then(|(column, row)| self.garden.plots[row][column]) {
            None if target.is_none() => "Geen vak binnen bereik".to_owned(),
            None => "Leeg".to_owned(),
            Some(plant) if plant.growth() >= 1.0 => {
                format!("{} klaar om te oogsten", plant.crop.name())
            }
            Some(plant) => format!(
                "{} groeit - nog {} s",
                plant.crop.name(),
                (plant.crop.seconds() - plant.age).ceil() as u32
            ),
        };
        frame.fill_rect(12.0, 12.0, 660.0, 70.0, Color::hex(0x304438));
        frame.draw_text(
            &format!("Klavertuin  |  {}", self.walker.view.label()),
            Vec2::new(22.0, 20.0),
            Color::hex(0xF8E7B8),
        );
        frame.draw_text(
            &format!(
                "Zaad: {}   Geoogst: {}   {status}",
                self.garden.seed.name(),
                self.garden.harvested
            ),
            Vec2::new(22.0, 40.0),
            Color::WHITE,
        );
        frame.draw_text(
            error.as_deref().unwrap_or(self.garden.message),
            Vec2::new(22.0, 59.0),
            Color::WHITE,
        );
        frame.fill_rect(12.0, 492.0, 910.0, 34.0, Color::hex(0x304438));
        frame.draw_text(
            if self.walker.view == View::Overview { "WASD/pijlen: vak   Spatie: planten/oogsten   1/2: zaad   V: camera" } else { "WASD: lopen   Pijlen/rechtermuis: kijken   Spatie: planten/oogsten   1/2: zaad   V: camera" },
            Vec2::new(22.0, 502.0),
            Color::WHITE,
        );
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = match args.next() {
        None => None,
        Some(arg) if arg == "--model" => {
            Some(args.next().ok_or("Geef een GLB- of glTF-pad na --model.")?)
        }
        _ => return Err("Gebruik cozy_farm_3d [--model PAD]".into()),
    };
    if args.next().is_some() {
        return Err("Gebruik cozy_farm_3d [--model PAD]".into());
    }
    let config = WindowConfig::new("Klavertuin", 960, 540)
        .with_logical_size(960, 540)
        .with_clear_color(Color::hex(0xD9E7CF))
        .with_backend(RenderBackend::Gpu);
    run_render_game(config, Farm::new(path.as_deref().map(Path::new))?)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::{Camera3D, Canvas, Renderer};

    #[test]
    fn plant_grow_harvest_and_replant() {
        let mut garden = Garden::new();
        garden.interact();
        garden.advance(4.0);
        garden.interact();
        assert_eq!(garden.harvested, 0);
        garden.advance(2.0);
        garden.interact();
        assert_eq!(garden.harvested, 1);
        assert!(garden.plots[0][0].is_none());
        garden.seed = Crop::Pumpkin;
        garden.interact();
        garden.advance(6.0);
        assert!(garden.plots[0][0].unwrap().growth() < 1.0);
        garden.advance(5.0);
        garden.interact();
        assert_eq!(garden.harvested, 2);
    }

    #[test]
    fn farm_submits_scene_and_import_without_a_window() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../scene_3d_showcase/assets/textured_panels.glb");
        let mut farm = Farm::new(Some(&path)).unwrap();
        farm.garden.interact();
        farm.garden.column = 1;
        farm.garden.seed = Crop::Pumpkin;
        farm.garden.interact();
        farm.garden.advance(11.0);
        farm.garden.column = 2;
        farm.garden.interact();
        let mut canvas = Canvas::new(320, 180);
        canvas
            .render_3d(&Camera3D::default(), |pass| farm.draw_world(pass))
            .unwrap()
            .unwrap();
        assert!(farm.model.is_some());
    }

    #[test]
    fn walking_limits_the_interaction_to_nearby_plots() {
        let mut farm = Farm::new(None).unwrap();
        assert_eq!(farm.target_plot(), None);
        farm.walker.walk(1.0, 0.0, 0.1);
        farm.walker.walk(1.0, 0.0, 0.1);
        assert_eq!(farm.target_plot(), Some((1, 2)));
        farm.walker.view = View::First;
        assert_eq!(farm.target_plot(), Some((1, 2)));
        farm.walker.view = View::Overview;
        assert_eq!(farm.target_plot(), Some((0, 0)));
    }

    #[test]
    #[ignore = "requires a physical GPU adapter"]
    fn textured_farm_renders_offscreen() {
        use veyra::{GpuRenderer, gpu};

        let mut farm = Farm::new(None).unwrap();
        farm.garden.interact();
        farm.garden.column = 1;
        farm.garden.seed = Crop::Pumpkin;
        farm.garden.interact();
        farm.garden.advance(11.0);

        let instance = gpu::create_instance();
        let adapter = gpu::request_adapter(&instance, None).expect("GPU-adapter ontbreekt");
        let (width, height) = (960, 540);
        let bg = Color::hex(0xD9E7CF);
        let mut renderer = GpuRenderer::try_new(
            &adapter,
            wgpu::TextureFormat::Rgba8Unorm,
            width,
            height,
            256,
        )
        .unwrap();
        let mut preview = None;
        for view in [View::Third, View::First, View::Overview] {
            farm.walker.view = view;
            renderer.update(|batch| {
                batch
                    .render_3d(&farm.walker.camera(), |pass| farm.draw_world(pass))
                    .unwrap()
                    .unwrap();
            });
            let pixels = renderer.read_pixels(bg).unwrap();
            assert!(
                pixels
                    .iter()
                    .filter(|&&pixel| pixel != bg.to_rgb_u32())
                    .count()
                    > 10_000,
                "lege render voor {}",
                view.label(),
            );
            if view == View::Third {
                preview = Some(pixels);
            }
        }
        assert!(renderer.cached_texture_count() >= 12);
        if let Some(path) = std::env::var_os("VEYRA_FARM_PREVIEW") {
            let file = std::fs::File::create(path).unwrap();
            let mut encoder = png::Encoder::new(file, width, height);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let rgb = preview
                .unwrap()
                .iter()
                .flat_map(|pixel| {
                    let [_, r, g, b] = pixel.to_be_bytes();
                    [r, g, b]
                })
                .collect::<Vec<_>>();
            encoder
                .write_header()
                .unwrap()
                .write_image_data(&rgb)
                .unwrap();
        }
    }
}
