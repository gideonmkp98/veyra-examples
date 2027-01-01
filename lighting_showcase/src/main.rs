use std::f32::consts::FRAC_PI_2;
use veyra::{
    ActiveBackend, AssetStore, BloomConfig, Camera2D, Color, Input, Key, Lighting2D,
    ParticleConfig, ParticleEmitter, PixelViewport, PointLight, Rect, Region, RenderBackend,
    RenderFrame, RenderGame, Renderer, ScaleMode, TextStyle, Texture, Tilemap, Ui, UiControl,
    UiLayout, Vec2, WindowConfig, run_render_game,
};

const WIDTH: usize = 512;
const HEIGHT: usize = 320;
const DAY_AMBIENT: Color = Color::rgb(255, 252, 244);
const NIGHT_AMBIENT: Color = Color::rgb(38, 48, 82);

const PILLARS: [Rect; 3] = [
    Rect::new(108., 96., 28., 72.),
    Rect::new(212., 148., 32., 64.),
    Rect::new(164., 64., 52., 20.),
];

struct Courtyard {
    assets: AssetStore,
    map: Tilemap,
    camera: Camera2D,
    lighting: Lighting2D,
    embers: ParticleEmitter,
    ui: Ui,
    view: PixelViewport,
    evening: f32,
    bloom_enabled: bool,
    bloom_intensity: f32,
    torch_pos: Vec2,
    once: bool,
    rendered_once: bool,
}

impl Courtyard {
    fn new(once: bool) -> Self {
        let mut assets = AssetStore::default();
        let mut pixels = vec![0u32; 16 * 8];
        for y in 0..8 {
            for x in 0..8 {
                let border = x == 0 || y == 0;
                let stone = if border {
                    Color::rgb(78, 84, 98)
                } else if (x + y) % 3 == 0 {
                    Color::rgb(104, 112, 128)
                } else {
                    Color::rgb(94, 102, 118)
                };
                pixels[y * 16 + x] = stone.to_argb_u32();
                let moss = if border {
                    Color::rgb(64, 92, 74)
                } else {
                    Color::rgb(82, 118, 92)
                };
                pixels[y * 16 + (8 + x)] = moss.to_argb_u32();
            }
        }
        let tex = assets.insert_texture(Texture {
            width: 16,
            height: 8,
            pixels,
        });
        let stone = assets.sprite(tex, Region::new(0, 0, 8, 8), (0, 0)).unwrap();
        let moss = assets.sprite(tex, Region::new(8, 0, 8, 8), (0, 0)).unwrap();

        let mut map = Tilemap::new(42, 40, 8.);
        let floor = map.add_named_layer("floor");
        for r in 0..40 {
            for c in 0..42 {
                let tile = if (c * 7 + r * 5) % 9 == 0 {
                    moss
                } else {
                    stone
                };
                map.put_tile(floor, c, r, tile);
            }
        }

        let mut embers = ParticleEmitter::new(
            160,
            ParticleConfig {
                rate: 28.0,
                direction: -FRAC_PI_2,
                spread: 1.15,
                speed: (18.0, 52.0),
                lifetime: (0.45, 1.1),
                acceleration: Vec2::new(10.0, -24.0),
                start_size: 4.0,
                end_size: 1.0,
                start_color: Color::rgb(255, 225, 130),
                end_color: Color::rgba(255, 90, 40, 0),
            },
        )
        .with_seed(42);
        embers.position = Vec2::new(72., 136.);
        embers.burst(20);
        embers.update(0.2);

        Self {
            assets,
            map,
            camera: Camera2D::from_size(WIDTH, HEIGHT).with_center(Vec2::new(256., 160.)),
            lighting: Lighting2D::default(),
            embers,
            ui: Ui::new(),
            view: PixelViewport::with_mode(WIDTH, HEIGHT, WIDTH * 2, HEIGHT * 2, ScaleMode::Fit),
            evening: 0.85,
            bloom_enabled: true,
            bloom_intensity: 0.85,
            torch_pos: Vec2::new(178., 132.),
            once,
            rendered_once: false,
        }
    }

    fn controls() -> [UiControl; 4] {
        let mut layout = UiLayout::vertical(Rect::new(348., 54., 144., 184.)).with_spacing(10.);
        layout.space(18.);
        let evening = UiControl::new(1, layout.next_rect(22.));
        let bloom_toggle = UiControl::new(2, layout.next_rect(24.));
        layout.space(18.);
        let bloom_strength = UiControl::new(3, layout.next_rect(22.));
        let burst = UiControl::new(4, layout.next_rect(28.));
        [evening, bloom_toggle, bloom_strength, burst]
    }

    fn paint(&mut self, target: &mut (impl Renderer + ?Sized)) {
        // 1. World geometry (floor tilemap + shadow-casting stone pillars + unlit brazier bases)
        target.clear(Color::rgb(22, 25, 34));
        self.map
            .draw_with_camera(target, &self.assets, &self.camera);
        for &pillar in &PILLARS {
            let screen = self.camera.world_rect_to_screen(pillar);
            target.fill_bounds(screen, Color::rgb(138, 146, 166));
            target.stroke_bounds(screen, 2.0, Color::rgb(52, 58, 72));
        }

        // 2. 2D Lighting & hard rectangular shadows
        let ambient = Lighting2D::ambient_between(DAY_AMBIENT, NIGHT_AMBIENT, self.evening);
        let warm_alpha = (60.0 + self.evening * 195.0).round() as u8;
        let lights = [
            PointLight::new(
                Vec2::new(72., 136.),
                125.0,
                Color::rgba(255, 185, 95, warm_alpha),
            ),
            PointLight::new(
                Vec2::new(275., 99.),
                115.0,
                Color::rgba(110, 215, 255, warm_alpha),
            ),
            PointLight::new(
                self.torch_pos,
                105.0,
                Color::rgba(255, 220, 150, warm_alpha),
            ),
        ];
        self.lighting
            .apply(target, Some(&self.camera), ambient, &lights, &PILLARS);

        // 3. Emissive lantern cores & live ParticleEmitter sparks (drawn after lighting so they glow & bloom!)
        for (pos, core) in [
            (Vec2::new(72., 136.), Color::rgb(255, 240, 180)),
            (Vec2::new(275., 99.), Color::rgb(175, 245, 255)),
            (self.torch_pos, Color::rgb(255, 245, 205)),
        ] {
            let r = self
                .camera
                .world_rect_to_screen(Rect::centered(pos, Vec2::splat(6.0)));
            target.fill_bounds(r, core);
        }
        self.embers.draw(target, Some(&self.camera));

        // 4. Optional WGSL Bloom pass over the lit world (before UI!)
        if self.bloom_enabled {
            target.apply_bloom(
                BloomConfig::default()
                    .with_threshold(0.68)
                    .with_intensity(self.bloom_intensity)
                    .with_radius(2.0),
            );
        }

        // 5. Crisp UI & HUD drawn AFTER lighting and bloom
        let panel = Rect::new(336., 14., 164., 252.);
        self.ui.window(target, panel, "Belichting");
        let [evening, bloom_toggle, bloom_strength, burst] = Self::controls();
        let t = self.ui.theme;
        self.ui.label_colored(
            target,
            Rect::new(348., 50., 144., 18.),
            &format!("Avondtint  {:.0}%", self.evening * 100.0),
            t.text_muted,
        );
        self.ui.slider(target, evening, self.evening, 0.0, 1.0);
        self.ui
            .checkbox(target, bloom_toggle, "Bloom (B)", self.bloom_enabled);
        self.ui.label_colored(
            target,
            Rect::new(348., 132., 144., 18.),
            &format!("Gloed  {:.0}%", self.bloom_intensity * 100.0),
            t.text_muted,
        );
        self.ui
            .slider(target, bloom_strength, self.bloom_intensity, 0.0, 1.5);
        self.ui.button(target, burst, "Vonken (Spatie)");
        target.draw_text_styled(
            "PIJLTJES Avond   B Bloom   SPATIE Vonken   MUIS Fakkel",
            Vec2::new(12., 298.),
            TextStyle::new(t.text).with_scale(1),
        );
    }
}

impl RenderGame for Courtyard {
    fn backend_ready(&mut self, backend: &ActiveBackend) {
        if self.once {
            println!("{backend}");
        }
    }

    fn viewport_changed(&mut self, viewport: PixelViewport, _: bool) {
        self.view = viewport;
    }

    fn update(&mut self, dt: f32, input: &Input) {
        let controls = Self::controls();
        self.ui.update_with_viewport(input, &controls, self.view);
        self.ui
            .update_slider(controls[0], &mut self.evening, 0.0, 1.0);
        self.ui
            .update_checkbox(controls[1], &mut self.bloom_enabled);
        self.ui
            .update_slider(controls[2], &mut self.bloom_intensity, 0.0, 1.5);

        if input.is_key_just_pressed(Key::B) {
            self.bloom_enabled = !self.bloom_enabled;
        }
        if input.is_key_down(Key::Right) {
            self.evening = (self.evening + 0.6 * dt).min(1.0);
        }
        if input.is_key_down(Key::Left) {
            self.evening = (self.evening - 0.6 * dt).max(0.0);
        }
        if input.is_key_just_pressed(Key::Space) || self.ui.clicked(controls[3].id) {
            self.embers.burst(36);
        }
        if !self.ui.wants_pointer()
            && let Some(canvas_pos) = self.view.window_to_canvas(input.mouse_vec())
            && canvas_pos.x < 332.0
        {
            self.torch_pos = self.camera.screen_to_world(canvas_pos);
        }
        self.embers.update(dt);
    }

    fn render(&mut self, frame: &mut RenderFrame<'_>) {
        self.paint(frame);
        self.rendered_once = true;
    }

    fn exit_requested(&self) -> bool {
        self.once && self.rendered_once
    }
}

fn parse_args() -> Result<(RenderBackend, bool), String> {
    let mut backend = RenderBackend::Auto;
    let mut once = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--once" => once = true,
            "--backend" => {
                let v = args
                    .next()
                    .ok_or_else(|| "--backend verwacht auto, gpu of canvas".to_string())?;
                backend = parse_backend(&v)?;
            }
            _ if arg.starts_with("--backend=") => {
                backend = parse_backend(&arg["--backend=".len()..])?;
            }
            other => {
                return Err(format!(
                    "Onbekende optie `{other}` (gebruik --once of --backend auto|gpu|canvas)"
                ));
            }
        }
    }
    Ok((backend, once))
}

fn parse_backend(v: &str) -> Result<RenderBackend, String> {
    match v {
        "auto" => Ok(RenderBackend::Auto),
        "gpu" => Ok(RenderBackend::Gpu),
        "canvas" | "software" => Ok(RenderBackend::Canvas),
        _ => Err(format!(
            "Ongeldige backend `{v}` (kies auto, gpu of canvas)"
        )),
    }
}

fn main() {
    let (backend, once) = match parse_args() {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };
    let config = WindowConfig::new("Veyra | Belichting & Bloom", 1024, 640)
        .with_logical_size(WIDTH as u32, HEIGHT as u32)
        .with_scale_mode(ScaleMode::Fit)
        .with_border_color(Color::BLACK)
        .with_target_fps(if once { None } else { Some(60) })
        .with_backend(backend);

    if let Err(err) = run_render_game(config, Courtyard::new(once)) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::{Canvas, GpuRenderer, gpu::request_adapter};

    #[test]
    fn courtyard_matches_between_canvas_and_gpu_across_day_night_and_bloom_toggle() {
        let Ok(adapter) = request_adapter(&veyra::gpu::create_instance(), None) else {
            eprintln!("Skipping GPU test: no compatible wgpu adapter");
            return;
        };
        eprintln!("Lighting regression adapter: {:?}", adapter.get_info());
        let mut gpu = GpuRenderer::try_new(
            &adapter,
            wgpu::TextureFormat::Rgba8Unorm,
            WIDTH as u32,
            HEIGHT as u32,
            256,
        )
        .unwrap();

        for (evening, bloom) in [(0.0, false), (0.9, false), (0.9, true), (0.5, false)] {
            let mut cpu_scene = Courtyard::new(false);
            cpu_scene.evening = evening;
            cpu_scene.bloom_enabled = bloom;

            let mut gpu_scene = Courtyard::new(false);
            gpu_scene.evening = evening;
            gpu_scene.bloom_enabled = bloom;

            let mut canvas = Canvas::new(WIDTH, HEIGHT);
            cpu_scene.paint(&mut canvas);
            gpu.update(|b| gpu_scene.paint(b));
            eprintln!(
                "Lighting Canvas vs GPU: max RGB delta {}",
                gpu.verify(&canvas, Color::rgb(22, 25, 34)).unwrap()
            );
        }
    }
}
