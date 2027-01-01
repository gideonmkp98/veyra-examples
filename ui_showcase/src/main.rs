mod landscape;

use veyra::{
    ActiveBackend, Color, FontStore, Input, Key, PixelViewport, Rect, RenderBackend, RenderFrame,
    RenderGame, Renderer, ScaleMode, ScrollState, TextEdit, TextStyle, Ui, UiControl, UiLayout,
    UiTheme, Vec2, WindowConfig, run_render_game,
};

const WIDTH: usize = 576;
const HEIGHT: usize = 360;
const LIST: Rect = Rect::new(28., 226., 278., 88.);
const ROW: f32 = 30.;
const CONTENT: f32 = ROW * landscape::PALETTES.len() as f32 - 2.;
const THEME: UiControl = UiControl::new(1, Rect::new(428., 12., 132., 26.));
const CANCEL: UiControl = UiControl::new(6, Rect::new(154., 202., 128., 30.));
const CONFIRM: UiControl = UiControl::new(7, Rect::new(294., 202., 128., 30.));

struct Studio {
    ui: Ui,
    fonts: FontStore,
    view: PixelViewport,
    name: TextEdit,
    palette: usize,
    altitude: f32,
    stars: bool,
    light: bool,
    dialog: bool,
    scroll: ScrollState,
    time: f32,
    once: bool,
    rendered_once: bool,
}

impl Studio {
    fn new(once: bool) -> Self {
        Self {
            ui: Ui::new(),
            fonts: FontStore::default(),
            view: PixelViewport::with_mode(WIDTH, HEIGHT, WIDTH * 2, HEIGHT * 2, ScaleMode::Fit),
            name: TextEdit::new("Nachtmeer", 18),
            palette: 0,
            altitude: 0.65,
            stars: true,
            light: false,
            dialog: false,
            scroll: ScrollState::new(),
            time: 0.,
            once,
            rendered_once: false,
        }
    }

    fn settings() -> [UiControl; 4] {
        let mut layout = UiLayout::vertical(Rect::new(346., 116., 198., 198.)).with_spacing(12.);
        let name = UiControl::new(2, layout.next_rect(30.));
        layout.space(24.);
        let slider = UiControl::new(3, layout.next_rect(24.));
        let stars = UiControl::new(4, layout.next_rect(24.));
        layout.space(24.);
        let reset = UiControl::new(5, layout.next_rect(32.));
        [name, slider, stars, reset]
    }

    fn swatches(&self) -> [UiControl; landscape::PALETTES.len()] {
        let mut layout =
            UiLayout::vertical(self.scroll.content_rect(LIST, CONTENT)).with_spacing(2.);
        std::array::from_fn(|i| {
            let mut row = layout.next_rect(ROW - 2.);
            row.w -= 10.;
            UiControl::new(10 + i as u64, row).clipped(LIST)
        })
    }

    fn paint(&mut self, c: &mut (impl Renderer + ?Sized)) {
        let ui = &self.ui;
        let t = ui.theme;
        let swatches = self.swatches();
        c.clear(t.background);
        for (i, h) in [10., 20., 14.].into_iter().enumerate() {
            c.fill_rect(16. + i as f32 * 6., 35. - h, 4., h, t.accent);
        }
        ui.label(
            c,
            Rect::new(44., 10., 360., 30.),
            "Veyra   /   Landschapsstudio",
        );
        ui.button(c, THEME, if self.light { "Donker" } else { "Licht" });
        ui.panel(c, Rect::new(16., 50., 302., 276.));
        landscape::draw(c, self.palette, self.altitude, self.stars);
        c.fill_rect(34., 165., 122., 18., Color::BLACK.with_alpha(155));
        c.draw_text_styled(
            self.name.text(),
            Vec2::new(40., 170.),
            TextStyle::new(Color::WHITE).with_scale(1),
        );
        ui.label(c, Rect::new(28., 194., 270., 28.), "Kleurenpalet");

        self.scroll.draw(c, LIST, CONTENT, |c, _| {
            for (i, control) in swatches.iter().copied().enumerate() {
                let (name, colors) = landscape::PALETTES[i];
                ui.button(c, control, name);
                for (j, rgb) in colors.iter().enumerate() {
                    c.fill_rect(
                        control.bounds.x + 8. + j as f32 * 8.,
                        control.bounds.y + 8.,
                        8.,
                        12.,
                        Color::hex(*rgb),
                    );
                }
                if self.palette == i {
                    c.fill_rect(
                        control.bounds.right() - 16.,
                        control.bounds.y + 10.,
                        8.,
                        8.,
                        t.accent,
                    );
                }
            }
        });
        self.scroll.scrollbar(c, &t, LIST, CONTENT);
        ui.window(c, Rect::new(330., 50., 230., 276.), "Instellingen");
        let [name, slider, stars, reset] = Self::settings();
        ui.label_colored(c, Rect::new(346., 90., 198., 22.), "Naam", t.text_muted);
        ui.text_field(c, &self.fonts, name, &mut self.name, self.time);
        ui.label_colored(
            c,
            Rect::new(346., 156., 198., 22.),
            &format!("Maanhoogte  {:.0}%", self.altitude * 100.),
            t.text_muted,
        );
        ui.slider(c, slider, self.altitude, 0., 1.);
        ui.checkbox(c, stars, "Sterren", self.stars);
        ui.button(c, reset, "Herstellen");
        c.draw_text_styled(
            "TAB  Focus     ENTER  Kies     MUISWIEL  Paletten     ESC  Terug",
            Vec2::new(16., 338.),
            TextStyle::new(t.text_muted).with_scale(1),
        );
        if self.dialog {
            ui.dialog(c, Rect::new(138., 112., 300., 136.), "Herstellen");
            ui.label(c, Rect::new(154., 155., 268., 34.), "Wijzigingen wissen?");
            ui.button(c, CANCEL, "Annuleren");
            ui.button(c, CONFIRM, "Herstel");
        }
    }
}

impl RenderGame for Studio {
    fn backend_ready(&mut self, backend: &ActiveBackend) {
        if self.once {
            println!("{backend}");
        }
    }

    fn clear_color(&self) -> Option<Color> {
        Some(self.ui.theme.background)
    }

    fn viewport_changed(&mut self, viewport: PixelViewport, _: bool) {
        self.view = viewport;
    }

    fn update(&mut self, dt: f32, input: &Input) {
        self.time += dt;
        if self.dialog {
            self.ui
                .update_with_viewport(input, &[CANCEL, CONFIRM], self.view);
            let confirm = self.ui.clicked(CONFIRM.id);
            if confirm || self.ui.clicked(CANCEL.id) || input.is_key_just_pressed(Key::Escape) {
                if confirm {
                    self.name = TextEdit::new("Nachtmeer", 18);
                    self.palette = 0;
                    self.altitude = 0.65;
                    self.stars = true;
                    self.scroll.reset();
                }
                self.dialog = false;
                self.ui.reset();
                self.ui.set_focus(5);
            }
            return;
        }
        let [name, slider, stars, reset] = Self::settings();
        let swatches = self.swatches();
        let mut controls = [THEME; 5 + landscape::PALETTES.len()];
        controls[1..5].copy_from_slice(&[name, slider, stars, reset]);
        controls[5..].copy_from_slice(&swatches);
        self.ui.update_with_viewport(input, &controls, self.view);
        if self.ui.clicked(THEME.id) {
            self.light = !self.light;
            self.ui.set_theme(if self.light {
                UiTheme::light()
            } else {
                UiTheme::dark()
            });
        }
        if self
            .ui
            .update_text_field(input, &self.fonts, name, &mut self.name)
            .submitted
        {
            self.ui.clear_focus();
        }
        self.ui.update_slider(slider, &mut self.altitude, 0., 1.);
        self.ui.update_checkbox(stars, &mut self.stars);
        for (i, control) in swatches.iter().enumerate() {
            if self.ui.clicked(control.id) {
                self.palette = i;
            }
        }
        self.scroll.update(&self.ui, LIST, CONTENT, ROW);
        if self.ui.clicked(reset.id) {
            self.dialog = true;
            self.ui.reset();
            self.ui.set_focus(CANCEL.id);
        }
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
    let config = WindowConfig::new("Veyra | UI Showcase", 1152, 720)
        .with_logical_size(WIDTH as u32, HEIGHT as u32)
        .with_scale_mode(ScaleMode::Fit)
        .with_border_color(Color::BLACK)
        .with_target_fps(if once { None } else { Some(60) })
        .with_close_on_escape(false)
        .with_backend(backend);

    if let Err(err) = run_render_game(config, Studio::new(once)) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::{Canvas, GpuRenderer, gpu::request_adapter};

    #[test]
    fn both_themes_render_and_the_dialog_covers_settings() {
        let mut game = Studio::new(false);
        let mut frame = Canvas::new(WIDTH, HEIGHT);
        for light in [false, true] {
            game.light = light;
            game.ui.set_theme(if light {
                UiTheme::light()
            } else {
                UiTheme::dark()
            });
            game.dialog = false;
            game.paint(&mut frame);
            assert_eq!(frame.pixels[0], game.ui.theme.background.to_rgb_u32());
            let preview = frame.pixels[70 * WIDTH + 50];
            game.dialog = true;
            game.paint(&mut frame);
            assert_ne!(frame.pixels[70 * WIDTH + 50], preview);
            assert_eq!(
                frame.pixels[150 * WIDTH + 160],
                game.ui.theme.panel.to_rgb_u32()
            );
        }
    }

    #[test]
    fn scrolled_list_excludes_hidden_rows() {
        let mut game = Studio::new(false);
        game.scroll.offset = CONTENT - LIST.h;
        let rows = game.swatches();
        assert!(!rows[0].bounds.intersects(LIST));
        assert_eq!(rows.last().unwrap().bounds.bottom(), LIST.bottom());
    }

    #[test]
    fn studio_ui_matches_between_canvas_and_gpu_in_both_themes_and_dialog() {
        let Ok(adapter) = request_adapter(&veyra::gpu::create_instance(), None) else {
            eprintln!("Skipping GPU test: no compatible wgpu adapter");
            return;
        };
        eprintln!("UI regression adapter: {:?}", adapter.get_info());
        let mut gpu = GpuRenderer::try_new(
            &adapter,
            wgpu::TextureFormat::Rgba8Unorm,
            WIDTH as u32,
            HEIGHT as u32,
            512,
        )
        .unwrap();

        let mut studio_cpu = Studio::new(false);
        studio_cpu.scroll.offset = 38.0;
        studio_cpu.ui.set_focus(2); // focus TextEdit so caret & selection render
        studio_cpu.name.select(0, 5);

        for (light, dialog) in [(false, false), (true, false), (false, true)] {
            studio_cpu.light = light;
            studio_cpu.dialog = dialog;
            studio_cpu.ui.set_theme(if light {
                UiTheme::light()
            } else {
                UiTheme::dark()
            });
            let bg = studio_cpu.ui.theme.background;

            let mut studio_gpu = Studio::new(false);
            studio_gpu.scroll.offset = 38.0;
            studio_gpu.ui.set_focus(2);
            studio_gpu.name.select(0, 5);
            studio_gpu.light = light;
            studio_gpu.dialog = dialog;
            studio_gpu.ui.set_theme(studio_cpu.ui.theme);

            let mut canvas = Canvas::new(WIDTH, HEIGHT);
            studio_cpu.paint(&mut canvas);
            gpu.update(|b| studio_gpu.paint(b));
            eprintln!(
                "UI Canvas vs GPU: max RGB delta {}",
                gpu.verify(&canvas, bg).unwrap()
            );
        }
    }
}
