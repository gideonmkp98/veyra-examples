use std::time::Duration;
use veyra::devtools::{Gui, Panels, game_input};
use veyra::imgui::{self, Condition};
use veyra::{
    ActiveBackend, AssetStore, Color, Input, Key, Material2D, MaterialStore, PassBlendMode,
    PixelViewport, Profiler, Rect, RenderBackend, RenderFrame, RenderGame, Renderer, ScaleMode,
    ShaderError, Sprite, SpriteDraw, SpriteView, TextStyle, Texture, Vec2, WindowConfig,
    run_render_game,
};

const LOGICAL_W: u32 = 512;
const LOGICAL_H: u32 = 320;

const WATER_WGSL: &str = r#"struct MaterialVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) texel: vec2f,
    @location(2) tint: vec4f,
    @location(3) @interpolate(flat) limit: vec4i,
}

struct MaterialGlobals {
    resolution_time: vec4f,
}

struct MaterialParams {
    p0: vec4f,
    p1: vec4f,
    p2: vec4f,
    p3: vec4f,
}

@group(0) @binding(1) var aux_tex: texture_2d<f32>;
@group(0) @binding(2) var<uniform> globals: MaterialGlobals;
@group(0) @binding(3) var<uniform> params: MaterialParams;

@fragment
fn fragment(in: MaterialVertex) -> @location(0) vec4f {
    let t = globals.resolution_time.z * params.p0.x;
    let wave = sin(in.uv.x * params.p0.y + t) * 0.035 + cos(in.uv.y * 14.0 - t * 1.3) * 0.025;
    let dims = vec2i(textureDimensions(aux_tex));
    let coord = vec2i(fract(in.uv * vec2f(3.0, 2.0) + vec2f(wave, t * 0.06)) * vec2f(dims)) % dims;
    let mask = textureLoad(aux_tex, max(coord, vec2i(0)), 0).r;
    let deep = vec3f(0.08, 0.24, 0.42);
    let crest = vec3f(0.32, 0.78, 0.96);
    let foam = smoothstep(0.62, 0.92, mask + wave * 4.0) * params.p0.z;
    let rgb = mix(deep, crest, clamp(in.uv.y * 0.65 + mask * 0.45, 0.0, 1.0)) + vec3f(foam);
    return vec4f(clamp(rgb, vec3f(0.0), vec3f(1.0)), params.p0.w) * in.tint;
}
"#;

const CRYSTAL_WGSL: &str = r#"struct MaterialVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) texel: vec2f,
    @location(2) tint: vec4f,
    @location(3) @interpolate(flat) limit: vec4i,
}

struct MaterialGlobals {
    resolution_time: vec4f,
}

struct MaterialParams {
    p0: vec4f,
    p1: vec4f,
    p2: vec4f,
    p3: vec4f,
}

@group(0) @binding(0) var primary_tex: texture_2d<f32>;
@group(0) @binding(2) var<uniform> globals: MaterialGlobals;
@group(0) @binding(3) var<uniform> params: MaterialParams;

@fragment
fn fragment(in: MaterialVertex) -> @location(0) vec4f {
    let shifted = in.texel - 0.4999 * vec2f(dpdx(in.texel.x), dpdy(in.texel.y));
    let coord = clamp(vec2i(floor(shifted)), in.limit.xy, in.limit.zw);
    let sample = textureLoad(primary_tex, coord, 0);
    if sample.a <= 0.0 {
        discard;
    }
    let pulse = 0.5 + 0.5 * sin(globals.resolution_time.z * params.p0.x + in.uv.y * 6.0);
    let glow = params.p0.y * pulse * params.p1.rgb;
    return vec4f(clamp(sample.rgb * in.tint.rgb + glow, vec3f(0.0), vec3f(1.0)), sample.a * in.tint.a);
}
"#;

const VIGNETTE_WGSL: &str = r#"struct MaterialVertex {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
    @location(1) texel: vec2f,
    @location(2) tint: vec4f,
    @location(3) @interpolate(flat) limit: vec4i,
}

struct MaterialParams {
    p0: vec4f,
    p1: vec4f,
    p2: vec4f,
    p3: vec4f,
}

@group(0) @binding(0) var primary_tex: texture_2d<f32>;
@group(0) @binding(3) var<uniform> params: MaterialParams;

@fragment
fn fragment(in: MaterialVertex) -> @location(0) vec4f {
    let dims = vec2i(textureDimensions(primary_tex));
    let hi = max(dims - vec2i(1), vec2i(0));
    let p = clamp(vec2i(in.position.xy), vec2i(0), hi);
    let shift = i32(round(params.p0.y));
    let r = textureLoad(primary_tex, clamp(p + vec2i(shift, 0), vec2i(0), hi), 0).r;
    let base = textureLoad(primary_tex, p, 0);
    let b = textureLoad(primary_tex, clamp(p - vec2i(shift, 0), vec2i(0), hi), 0).b;
    let centered = in.uv - vec2f(0.5, 0.5);
    let dist = dot(centered, centered) * 2.2;
    let vignette = clamp(1.0 - dist * params.p0.x, 0.15, 1.0);
    let scan = 1.0 - params.p0.z * f32(p.y % 2);
    return vec4f(vec3f(r, base.g, b) * vignette * scan, 1.0);
}
"#;

const BROKEN_WGSL: &str = "fn dit_is_geen_geldige_wgsl( -> vec4f { return 123; }";

struct ShaderWorkshop {
    assets: AssetStore,
    crystal_sprite: Sprite,
    materials: MaterialStore,
    water_mat: Material2D,
    crystal_mat: Material2D,
    post_mat: Material2D,
    errors: [Option<ShaderError>; 3],
    selected_material: usize,
    post_enabled: bool,
    show_devtools: bool,
    paused: bool,
    time: f32,
    window_size: (u32, u32),
    viewport: PixelViewport,
    backend: ActiveBackend,
    gui: Gui,
    panels: Panels,
    profiler: Profiler,
    once: bool,
    rendered_once: bool,
}

impl ShaderWorkshop {
    fn new(once: bool) -> Self {
        let mut assets = AssetStore::default();

        // 16x16 faceted crystal sprite
        let mut crystal_px = vec![0u32; 16 * 16];
        for y in 0..16isize {
            for x in 0..16isize {
                let dx = (x - 7).abs() + (y - 7).abs();
                if dx <= 7 {
                    let c = if dx == 7 {
                        Color::rgb(36, 74, 112)
                    } else if x < 8 && y < 8 {
                        Color::rgb(165, 240, 255)
                    } else if dx <= 3 {
                        Color::rgb(225, 255, 255)
                    } else {
                        Color::rgb(78, 172, 224)
                    };
                    crystal_px[y as usize * 16 + x as usize] = c.to_argb_u32();
                }
            }
        }
        let crystal_tex = assets.insert_texture(Texture {
            width: 16,
            height: 16,
            pixels: crystal_px,
        });
        let crystal_sprite = assets.full_sprite(crystal_tex, (8, 8)).unwrap();

        // 16x16 procedural ripple/caustic auxiliary texture
        let mut ripple_px = vec![0u32; 16 * 16];
        for y in 0..16usize {
            for x in 0..16usize {
                let v = (((x * 37 + y * 59) ^ (x * y * 13)) & 0xff) as u8;
                ripple_px[y * 16 + x] = Color::rgb(v, v, 255).to_argb_u32();
            }
        }
        let ripple_tex = assets.insert_texture(Texture {
            width: 16,
            height: 16,
            pixels: ripple_px,
        });

        let mut materials = MaterialStore::new();
        let water_shader = materials.register_wgsl("water_wave", WATER_WGSL);
        let crystal_shader = materials.register_wgsl("crystal_pulse", CRYSTAL_WGSL);
        let post_shader = materials.register_wgsl("vignette_scan", VIGNETTE_WGSL);

        let water_mat = Material2D::new(water_shader)
            .with_blend(PassBlendMode::Alpha)
            .with_aux_texture(Some(ripple_tex))
            .with_param(0, [2.4, 18.0, 0.35, 0.92]);
        let crystal_mat = Material2D::new(crystal_shader)
            .with_blend(PassBlendMode::Alpha)
            .with_param(0, [3.2, 0.45, 0.0, 0.0])
            .with_param(1, [0.35, 0.95, 1.0, 1.0]);
        let post_mat = Material2D::new(post_shader)
            .with_blend(PassBlendMode::Replace)
            .with_param(0, [0.55, 1.0, 0.08, 0.0]);

        Self {
            assets,
            crystal_sprite,
            materials,
            water_mat,
            crystal_mat,
            post_mat,
            errors: [None, None, None],
            selected_material: 0,
            post_enabled: true,
            show_devtools: true,
            paused: false,
            time: 0.5,
            window_size: (1152, 720),
            viewport: PixelViewport::with_mode(512, 320, 1152, 720, ScaleMode::Fit),
            backend: ActiveBackend::Canvas,
            gui: Gui::default(),
            panels: Panels::default(),
            profiler: Profiler::default(),
            once,
            rendered_once: false,
        }
    }

    fn build_devtools(&mut self, dt: f32, input: &Input) {
        if !self.show_devtools {
            return;
        }
        let [w, h] = [self.window_size.0 as usize, self.window_size.1 as usize];
        let ui = self.gui.begin(input, Duration::from_secs_f32(dt), [w, h]);
        ui.window("WGSL Materialen & GPU Devtools")
            .position([14.0, 14.0], Condition::FirstUseEver)
            .size([420.0, 560.0], Condition::FirstUseEver)
            .size_constraints([1.0, 1.0], ui.io().display_size.map(|size| (size - 14.0).max(1.0)))
            .build(|| {
                ui.text_wrapped(format!("Backend: {}", self.backend));
                if !self.backend.is_gpu() {
                    ui.text_wrapped("Canvas toont de basisscène. Start met --backend gpu om WGSL te bewerken en het resultaat te bekijken.");
                }
                self.panels.scene(ui, "ShaderWerkplaats", 1, 4);
                ui.separator();

                ui.checkbox("Pauzeer tijd (Spatie)", &mut self.paused);
                ui.same_line();
                ui.checkbox("Schermfilter pass (V)", &mut self.post_enabled);

                let names = ["Watergolf (quad)", "Kristalgloed (sprite)", "Vignet & scan (pass)"];
                ui.combo_simple_string("Materiaal", &mut self.selected_material, &names);

                let (mat, labels, default_src): (&mut Material2D, &[&str], &str) =
                    match self.selected_material {
                        0 => (
                            &mut self.water_mat,
                            &["p0: snelheid, freq, schuim, alpha"],
                            WATER_WGSL,
                        ),
                        1 => (
                            &mut self.crystal_mat,
                            &["p0: tempo, sterkte, -, -", "p1: gloed R, G, B, -"],
                            CRYSTAL_WGSL,
                        ),
                        _ => (
                            &mut self.post_mat,
                            &["p0: vignet, shift, scanline, -"],
                            VIGNETTE_WGSL,
                        ),
                    };
                let err = self.errors[self.selected_material].as_ref();
                self.panels
                    .material(ui, &mut self.materials, mat, labels, err);

                if ui.button("Test syntaxfout") {
                    let _ = self.materials.update_wgsl(mat.shader, BROKEN_WGSL);
                }
                ui.same_line();
                if ui.button("Herstel standaard WGSL") {
                    let _ = self.materials.update_wgsl(mat.shader, default_src);
                }

                ui.separator();
                if ui.collapsing_header("Asset preview (GPU TextureId)", imgui::TreeNodeFlags::empty())
                {
                    self.panels.assets(ui, &self.assets);
                }
                if ui.collapsing_header("Frame profiler", imgui::TreeNodeFlags::DEFAULT_OPEN) {
                    self.panels.profiler(ui, &mut self.profiler);
                }
            });
    }

    fn paint_scene(&mut self, target: &mut (impl Renderer + ?Sized)) {
        target.clear(Color::rgb(18, 22, 34));

        // Stone terrace & pillars behind the water basin
        target.fill_rect(24.0, 44.0, 260.0, 118.0, Color::rgb(34, 42, 60));
        target.stroke_rect(24.0, 44.0, 260.0, 118.0, 2.0, Color::rgb(68, 84, 112));
        for i in 0..4 {
            let px = 46.0 + i as f32 * 64.0;
            target.fill_rect(px, 56.0, 18.0, 96.0, Color::rgb(58, 70, 94));
        }

        // Custom WGSLsprite material: pulsing floating crystals
        let sprites: Vec<SpriteDraw> = (0..3)
            .map(|i| {
                let x = 86.0 + i as f32 * 68.0;
                let bob = (self.time * 2.2 + i as f32 * 1.4).sin() * 6.0;
                SpriteDraw::new(self.crystal_sprite, Vec2::new(x, 106.0 + bob)).with_scale(2.0)
            })
            .collect();
        target.render_sprites_with_material(
            &self.assets,
            &self.materials,
            &self.crystal_mat,
            self.time,
            &sprites,
            SpriteView::Offset(Vec2::ZERO),
        );

        // Custom WGSL quad material with auxiliary ripple texture: reflecting water basin
        let basin = Rect::new(24.0, 170.0, 260.0, 112.0);
        target.fill_rect_with_material(
            Some(&self.assets),
            &self.materials,
            &self.water_mat,
            self.time,
            basin,
            Color::WHITE,
        );
        target.stroke_bounds(basin, 2.0, Color::rgb(82, 134, 176));

        // Optional custom WGSL fullscreen post-processing pass
        if self.post_enabled {
            target.apply_material_pass(
                Some(&self.assets),
                &self.materials,
                &self.post_mat,
                self.time,
            );
        }

        // Crisp in-engine HUD bar drawn AFTER post-processing
        target.fill_rect(
            0.0,
            296.0,
            LOGICAL_W as f32,
            24.0,
            Color::rgba(10, 14, 22, 225),
        );
        target.draw_text_styled(
            "F1 Devtools   V Schermfilter   SPATIE Pauze",
            Vec2::new(12.0, 304.0),
            TextStyle::new(Color::rgb(215, 228, 245)),
        );

        self.errors = [
            target.shader_error(self.water_mat.shader),
            target.shader_error(self.crystal_mat.shader),
            target.shader_error(self.post_mat.shader),
        ];

        if self.show_devtools {
            self.gui.render_to(target, Some(&self.assets));
        }
    }
}

impl RenderGame for ShaderWorkshop {
    fn profiler(&mut self) -> Option<&mut Profiler> {
        Some(&mut self.profiler)
    }

    fn backend_ready(&mut self, backend: &ActiveBackend) {
        self.backend = backend.clone();
        if self.once {
            println!("{backend}");
        }
    }

    fn window_changed(&mut self, width: u32, height: u32, _focused: bool) {
        self.window_size = (width.max(1), height.max(1));
    }

    fn viewport_changed(&mut self, viewport: PixelViewport, _focused: bool) {
        self.viewport = viewport;
    }

    fn update(&mut self, dt: f32, input: &Input) {
        if self.once && self.rendered_once {
            return;
        }
        if input.is_key_just_pressed(Key::F1) {
            self.show_devtools = !self.show_devtools;
        }
        self.build_devtools(dt, input);

        let filtered = if self.show_devtools {
            game_input(input, self.gui.io())
        } else {
            std::borrow::Cow::Borrowed(input)
        };
        if filtered.is_key_just_pressed(Key::Space) {
            self.paused = !self.paused;
        }
        if filtered.is_key_just_pressed(Key::V) {
            self.post_enabled = !self.post_enabled;
        }
        if !self.paused {
            self.time += dt;
        }
    }

    fn render(&mut self, frame: &mut RenderFrame<'_>) {
        self.paint_scene(frame);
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
    let config = WindowConfig::new("Veyra | WGSL Materialen & GPU Devtools", 1152, 720)
        .with_logical_size(LOGICAL_W, LOGICAL_H)
        .with_scale_mode(ScaleMode::Fit)
        .with_border_color(Color::rgb(10, 12, 18))
        .with_target_fps(if once { None } else { Some(60) })
        .with_backend(backend);

    if let Err(err) = run_render_game(config, ShaderWorkshop::new(once)) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::{GpuRenderer, gpu::request_adapter};

    #[test]
    fn workshop_renders_materials_imgui_and_surfaces_shader_diagnostics_on_gpu() {
        let Ok(adapter) = request_adapter(&veyra::gpu::create_instance(), None) else {
            eprintln!("Skipping GPU test: no compatible wgpu adapter");
            return;
        };
        eprintln!(
            "Shader workshop regression adapter: {:?}",
            adapter.get_info()
        );
        let mut gpu = GpuRenderer::try_new(
            &adapter,
            wgpu::TextureFormat::Rgba8Unorm,
            LOGICAL_W,
            LOGICAL_H,
            128,
        )
        .unwrap();

        let mut app = ShaderWorkshop::new(false);
        app.window_size = (1024, 640);
        app.update(1.0 / 60.0, &Input::new());
        gpu.prepare(1024, 640, ScaleMode::Fit, |b| app.paint_scene(b));
        let pixels = gpu
            .read_pixels_sized(
                1024,
                640,
                ScaleMode::Fit,
                Color::rgb(18, 22, 34),
                Color::BLACK,
            )
            .unwrap();
        assert!(app.errors.iter().all(|e| e.is_none()));
        assert_eq!(pixels.len(), 1024 * 640);

        // Inject invalid WGSL and verify ShaderError is captured without panicking.
        app.materials
            .update_wgsl(app.water_mat.shader, BROKEN_WGSL)
            .unwrap();
        app.update(1.0 / 60.0, &Input::new());
        gpu.prepare(1024, 640, ScaleMode::Fit, |b| app.paint_scene(b));
        let err = app.errors[0].as_ref().expect("expected compile diagnostic");
        assert_eq!(err.label, "water_wave");
        assert!(!err.message.is_empty());

        // Restore valid WGSL and verify diagnostic clears.
        app.materials
            .update_wgsl(app.water_mat.shader, WATER_WGSL)
            .unwrap();
        app.update(1.0 / 60.0, &Input::new());
        gpu.prepare(1024, 640, ScaleMode::Fit, |b| app.paint_scene(b));
        assert!(app.errors[0].is_none());
    }
}
