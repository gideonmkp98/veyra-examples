use std::f32::consts::FRAC_PI_3;
use veyra::{
    AssetStore, Billboard3D, BillboardFacing, Camera3D, Color, DirectionalLight3D, GltfModel,
    Input, Key, Lighting3D, Material3D, MeshError, MeshId, MeshStore, PointLight3D, Region,
    RenderBackend, RenderFrame, RenderGame, Texture, TextureFilter3D, Transform3D, Vec2, Vec3,
    WindowConfig, import_gltf_bytes, run_render_game,
};

struct Showcase {
    assets: AssetStore,
    meshes: MeshStore,
    floor: MeshId,
    crate_mesh: MeshId,
    crate_material: Material3D,
    panels: GltfModel,
    hero: Billboard3D,
    lighting: Lighting3D,
    angle: f32,
    orthographic: bool,
    hybrid: bool,
    error: Option<String>,
    once: bool,
    rendered_once: bool,
}

impl Showcase {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut assets = AssetStore::default();
        let mut meshes = MeshStore::new();
        let panels = import_gltf_bytes(
            include_bytes!("../assets/textured_panels.glb"),
            &mut meshes,
            &mut assets,
        )?;
        let tiles = assets.insert_texture(Texture {
            width: 4,
            height: 4,
            pixels: (0..16)
                .map(|i| {
                    let color = if matches!(i % 4, 0 | 3) || matches!(i / 4, 0 | 3) {
                        Color::hex(0x754626)
                    } else {
                        Color::hex(0xD29854)
                    };
                    color.to_argb_u32()
                })
                .collect(),
        });
        let art = [
            "...yy...", "..yyyy..", "..ykyk..", "..yyyy..", ".bbbbbb.", "ybbyybby", ".bbbbbb.",
            "..b..b..", "..k..k..", ".kk..kk.",
        ];
        let pixels = art
            .iter()
            .flat_map(|row| row.bytes())
            .map(|pixel| match pixel {
                b'y' => Color::hex(0xFFC76B).to_argb_u32(),
                b'b' => Color::hex(0x4DD8C7).to_argb_u32(),
                b'k' => Color::hex(0x243650).to_argb_u32(),
                _ => 0,
            })
            .collect();
        let texture = assets.insert_texture(Texture {
            width: 8,
            height: 10,
            pixels,
        });
        let sprite = assets.sprite(texture, Region::new(0, 0, 8, 10), (4, 10))?;
        let hero = Billboard3D::new(sprite, Vec3::ZERO, Vec2::new(1.76, 2.2))
            .with_facing(BillboardFacing::YAxis)
            .with_unlit(true);
        let lighting = Lighting3D::new(Color::hex(0xC0D2FF), 0.35)
            .with_directional(Some(DirectionalLight3D::new(
                Vec3::new(-0.4, -1.0, -0.5),
                Color::hex(0xFFF2DA),
                0.75,
            )))
            .with_point_lights(&[PointLight3D::new(
                Vec3::new(-1.7, 1.0, 1.8),
                5.0,
                Color::hex(0xFF934D),
                1.8,
            )])?;
        Ok(Self {
            assets,
            floor: meshes.insert_plane(12.0, 12.0)?,
            crate_mesh: meshes.insert_cube(Vec3::ONE)?,
            crate_material: Material3D::textured(tiles).with_filter(TextureFilter3D::Nearest),
            meshes,
            panels,
            hero,
            lighting,
            angle: 0.0,
            orthographic: false,
            hybrid: true,
            error: None,
            once: false,
            rendered_once: false,
        })
    }
}

impl RenderGame for Showcase {
    fn update(&mut self, dt: f32, input: &Input) {
        let left = i32::from(input.is_key_down(Key::Left));
        let right = i32::from(input.is_key_down(Key::Right));
        self.angle += (right - left) as f32 * dt;
        if input.is_key_just_pressed(Key::P) {
            self.orthographic = !self.orthographic;
        }
        if input.is_key_just_pressed(Key::H) {
            self.hybrid = !self.hybrid;
        }
    }

    fn render(&mut self, frame: &mut RenderFrame<'_>) {
        let position = Vec3::new(7.5 * self.angle.sin(), 3.2, 7.5 * self.angle.cos());
        let target = Vec3::new(0.0, 1.0, 0.0);
        let camera = if self.orthographic {
            Camera3D::orthographic(position, target, 6.5)
        } else {
            Camera3D::perspective(position, target, FRAC_PI_3)
        };
        let scene = frame.render_3d(&camera, |pass| -> Result<(), MeshError> {
            pass.set_lighting(&self.lighting);
            pass.draw_mesh(
                &self.meshes,
                None,
                self.floor,
                Transform3D::IDENTITY,
                Material3D::from_color(Color::hex(0x48576C)),
            )?;
            pass.draw_mesh(
                &self.meshes,
                Some(&self.assets),
                self.crate_mesh,
                Transform3D::from_translation(Vec3::new(0.68, 0.7, 1.0))
                    .with_scale(Vec3::new(0.9, 1.4, 0.9)),
                self.crate_material,
            )?;
            pass.draw_gltf_model(
                &self.meshes,
                Some(&self.assets),
                &self.panels,
                Transform3D::from_translation(Vec3::new(0.0, 1.1, -2.0)),
            )?;
            if self.hybrid {
                pass.draw_billboard(&self.assets, self.hero)?;
            }
            Ok(())
        });
        self.error = match scene {
            Err(error) => Some(error.to_string()),
            Ok(Err(error)) => Some(error.to_string()),
            Ok(Ok(())) => None,
        };

        let camera_mode = if self.orthographic {
            "Orthografisch"
        } else {
            "Perspectief"
        };
        let scene_mode = if self.hybrid {
            "Hybride"
        } else {
            "Volledig 3D"
        };
        frame.fill_rect(8.0, 8.0, 390.0, 52.0, Color::hex(0x162033));
        frame.draw_text(
            &format!("[P] {camera_mode}   [H] {scene_mode}"),
            Vec2::new(16.0, 16.0),
            Color::WHITE,
        );
        frame.draw_text(
            "Pijltjes links/rechts: draaien",
            Vec2::new(16.0, 36.0),
            Color::WHITE,
        );
        if let Some(error) = &self.error {
            frame.draw_text(error, Vec2::new(16.0, 72.0), Color::RED);
            assert!(!self.once, "3D-testframe mislukt: {error}");
        }
        self.rendered_once = true;
    }

    fn exit_requested(&self) -> bool {
        self.once && self.rendered_once
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut showcase = Showcase::new()?;
    for arg in std::env::args().skip(1) {
        if arg != "--once" {
            return Err(format!("Onbekende optie: {arg} (gebruik --once)").into());
        }
        showcase.once = true;
    }
    let config = WindowConfig::new("Veyra | 3D en hybride 2.5D", 960, 540)
        .with_clear_color(Color::hex(0x212D45))
        .with_backend(RenderBackend::Gpu);
    let backend = run_render_game(config, showcase)?;
    println!("{backend}");
    Ok(())
}
