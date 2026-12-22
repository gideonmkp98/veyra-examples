use veyra::imgui;
use crate::scene::Scene;
use imgui::{Condition, Context, FontConfig, FontSource, StyleColor as S, Ui};
use veyra::Canvas;

const TEAL: [f32; 4] = [0.35, 0.93, 0.81, 1.];
const GOLD: [f32; 4] = [1., 0.74, 0.43, 1.];
pub const LIMITS: [Option<u32>; 6] = [Some(30), Some(60), Some(120), Some(144), Some(240), None];

pub fn theme(ctx: &mut Context) {
    let win = std::env::var_os("WINDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_default();
    let font = [
        win.join("Fonts/segoeui.ttf"),
        "/System/Library/Fonts/Supplemental/Arial.ttf".into(),
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".into(),
    ]
    .into_iter()
    .filter(|path| path.is_absolute())
    .find_map(|path| std::fs::read(path).ok());
    let config = Some(FontConfig {
        oversample_h: 2,
        oversample_v: 2,
        ..Default::default()
    });
    let source = match font.as_deref() {
        Some(data) => FontSource::TtfData {
            data,
            size_pixels: 19.,
            config,
        },
        None => FontSource::DefaultFontData { config: None },
    };
    ctx.fonts().add_font(&[source]);
    let s = ctx.style_mut();
    s.window_rounding = 8.;
    s.frame_rounding = 4.;
    s.grab_rounding = 4.;
    s.window_padding = [15., 14.];
    s.item_spacing = [9., 8.];
    s.frame_padding = [8., 5.];
    let surface = [0.075, 0.108, 0.17, 0.98];
    let raised = [0.13, 0.19, 0.28, 1.];
    let accent = [0.12, 0.42, 0.44, 1.];
    for (key, col) in [
        (S::WindowBg, surface),
        (S::PopupBg, surface),
        (S::TitleBg, raised),
        (S::TitleBgActive, accent),
        (S::Border, [0.25, 0.36, 0.47, 0.6]),
        (S::Text, [0.89, 0.93, 1., 1.]),
        (S::TextDisabled, [0.54, 0.65, 0.78, 1.]),
        (S::FrameBg, raised),
        (S::FrameBgHovered, [0.16, 0.27, 0.4, 1.]),
        (S::SliderGrab, [0.09, 0.48, 0.46, 1.]),
        (S::SliderGrabActive, [0.16, 0.55, 0.51, 1.]),
        (S::CheckMark, TEAL),
        (S::Button, raised),
        (S::ButtonHovered, accent),
        (S::Header, accent),
        (S::HeaderHovered, [0.15, 0.31, 0.41, 1.]),
        (S::PlotLines, TEAL),
        (S::Separator, raised),
    ] {
        s[key] = col;
    }
}

pub struct Panels {
    pub show: bool,
    pub profile: bool,
    pub demo: bool,
    pub reset_layout: bool,
    pub limit: usize,
    pub scene_ms: f32,
    pub ui_ms: f32,
    pub triangles: i32,
    history: [f32; 150],
    samples: usize,
    prev: [f32; 2],
    guide: bool,
}
impl Default for Panels {
    fn default() -> Self {
        Self {
            show: true,
            profile: true,
            demo: false,
            reset_layout: true,
            limit: 2,
            scene_ms: 0.,
            ui_ms: 0.,
            triangles: 0,
            history: [0.; 150],
            samples: 0,
            prev: [0.; 2],
            guide: false,
        }
    }
}
impl Panels {
    pub fn record(&mut self, ms: f32) {
        self.history.rotate_left(1);
        self.history[149] = ms;
        self.samples = (self.samples + 1).min(150);
    }
    pub fn draw(&mut self, ui: &Ui, s: &mut Scene, c: &Canvas) {
        if !self.show {
            return;
        }
        let [w, h] = ui.io().display_size;
        let place = if self.reset_layout || self.prev != [w, h] {
            Condition::Always
        } else {
            Condition::FirstUseEver
        };
        self.prev = [w, h];
        self.reset_layout = false;
        let panel_w = 310f32.min((w - 24.).max(150.));
        let right = (w - panel_w - 16.).max(0.);
        let top = if w < 1030. { 102. } else { 66. };
        ui.window("Werkbalk")
            .title_bar(false)
            .movable(false)
            .resizable(false)
            .scroll_bar(false)
            .position([0., 0.], Condition::Always)
            .size([w, top - 12.], Condition::Always)
            .build(|| {
                ui.text_colored(TEAL, "VEYRA");
                ui.same_line();
                ui.text(" /  ORBIT LAB");
                ui.same_line_with_spacing(0., 25.);
                if ui.button(if s.paused { "Afspelen" } else { "Pauzeren" }) {
                    s.paused = !s.paused;
                }
                ui.same_line();
                if ui.button("Stap +1/60 s") {
                    s.paused = true;
                    s.advance(1. / 60.);
                }
                ui.same_line();
                if ui.button("Reset scene") {
                    *s = Scene::default();
                }
                if w >= 1030. {
                    ui.same_line_with_spacing(0., 22.);
                }
                ui.checkbox("Profiler [F3]", &mut self.profile);
                ui.same_line();
                ui.checkbox("ImGui demo [F2]", &mut self.demo);
                ui.same_line();
                ui.checkbox("Hoe werkt dit?", &mut self.guide);
                if w >= 1210. {
                    ui.same_line_with_spacing(0., 30.);
                    ui.text_disabled("F1  UI    F4  Layout");
                }
            });
        ui.window("Scene  /  Inspector")
            .position([16., top], place)
            .size([panel_w, (h - top - 18.).clamp(240., 625.)], place)
            .build(|| {
                ui.text_colored(TEAL, "HIERARCHIE");
                for (i, b) in s.bodies.iter().enumerate() {
                    let _id = ui.push_id_usize(i);
                    let [r, g, blue] = b.color;
                    ui.text_colored([r, g, blue, 1.], "#");
                    ui.same_line();
                    if ui
                        .selectable_config(format!(
                            "{}###body",
                            if b.name.is_empty() {
                                "Naamloos"
                            } else {
                                &b.name
                            }
                        ))
                        .selected(s.selected == i)
                        .build()
                    {
                        s.selected = i;
                    }
                }
                ui.spacing();
                ui.separator();
                ui.spacing();
                ui.text_colored(TEAL, "EIGENSCHAPPEN");
                let scale = s.scale(c);
                let b = &mut s.bodies[s.selected];
                let _id = ui.push_id_usize(s.selected);
                ui.input_text("Naam", &mut b.name).build();
                ui.checkbox("Zichtbaar", &mut b.visible);
                ui.same_line();
                ui.checkbox("Ringen", &mut b.rings);
                ui.color_edit3("Kleur", &mut b.color);
                ui.slider_config("Straal", 4., 80.)
                    .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                    .build(&mut b.size);
                if s.selected != 0 {
                    ui.slider_config("Baan", 65., 390.)
                        .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                        .build(&mut b.distance);
                    ui.slider_config("Snelheid", -1., 1.)
                        .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                        .build(&mut b.speed);
                    ui.slider_config("Hoek", 0., std::f32::consts::TAU)
                        .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                        .build(&mut b.angle);
                }
                ui.spacing();
                ui.separator();
                let pos = b.pos(c, scale);
                ui.text_disabled(format!("Positie   {:.0} x {:.0} px", pos[0], pos[1]));
                ui.text_wrapped("Klik op een planeet of kies een object hierboven.");
            });
        ui.window("Simulatie")
            .position([right, top], place)
            .size([panel_w, 264.], place)
            .build(|| {
                ui.slider_config("Tempo", 0.05, 5.)
                    .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                    .build(&mut s.tempo);
                ui.slider_config("Zoom", 0.35, 2.4)
                    .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                    .build(&mut s.zoom);
                let mut stars = s.stars as i32;
                if ui
                    .slider_config("Sterren", 0, 20000)
                    .flags(imgui::SliderFlags::ALWAYS_CLAMP)
                    .build(&mut stars)
                {
                    s.stars = stars as usize;
                }
                ui.checkbox("Banen", &mut s.paths);
                ui.same_line();
                ui.checkbox("Labels", &mut s.labels);
                ui.combo_simple_string(
                    "FPS-limiet",
                    &mut self.limit,
                    &["30", "60", "120", "144", "240", "Vrij"],
                );
                ui.text_disabled("Scroll om te zoomen");
            });
        if self.profile {
            ui.window("Profiler  /  Live")
                .opened(&mut self.profile)
                .position([right, top + 278.], place)
                .size([panel_w, (h - top - 295.).clamp(155., 352.)], place)
                .build(|| {
                    let count = self.samples.clamp(1, 60);
                    let ms = self.history[150 - count..].iter().sum::<f32>() / count as f32;
                    ui.text_colored(TEAL, format!("{:5.1} FPS", 1000. / ms.max(0.01)));
                    ui.same_line();
                    ui.text(format!("{ms:.2} ms / frame"));
                    let max = self.history.iter().copied().fold(16.67_f32, f32::max);
                    ui.plot_lines("##frame", &self.history)
                        .graph_size([ui.content_region_avail()[0], 78.])
                        .scale_min(0.)
                        .scale_max(max)
                        .overlay_text(format!("0 - {max:.1} ms"))
                        .build();
                    ui.text_disabled("Laatste 150 frames");
                    ui.separator();
                    ui.text(format!("Scene tekenen     {:6.2} ms", self.scene_ms));
                    ui.text(format!("ImGui tekenen     {:6.2} ms", self.ui_ms));
                    ui.text(format!("UI-driehoeken     {:6}", self.triangles));
                    ui.text(format!("Canvas         {} x {}", c.width, c.height));
                    ui.text_colored(
                        GOLD,
                        if s.paused {
                            "GEPAUZEERD"
                        } else {
                            "SIMULATIE ACTIEF"
                        },
                    );
                });
        }
        if self.guide {
            ui.window("Zo werkt imgui-rs").opened(&mut self.guide).position([(w/2.-240.).max(0.),top+10.],Condition::FirstUseEver).size([480.,345.],Condition::FirstUseEver).build(||{
 ui.text_colored(TEAL,"01   Rust bewaart de toestand");
 ui.text_wrapped("De scene bezit de planeten. ImGui leent de waarden elk frame en past ze direct aan.");
 ui.separator();ui.text_colored(TEAL,"02   Probeer dezelfde schuifregelaar");
 ui.text("ui.slider(\"Zoom\", 0.35, 2.4, &mut s.zoom);");
 ui.slider_config("Zoom",0.35,2.4).flags(imgui::SliderFlags::ALWAYS_CLAMP).build(&mut s.zoom);
 ui.separator();ui.text_colored(TEAL,"03   Veyra tekent het resultaat");
 ui.text_wrapped("Na de scene tekent de CPU de driehoeken van ImGui op het Canvas. Bekijk de kosten in de profiler.");
 if ui.button("Open de officiele widgetdemo"){self.demo=true;}
 });
        }
        if self.demo {
            ui.show_demo_window(&mut self.demo);
        }
        let draw = ui.get_background_draw_list();
        let scale = s.scale(c);
        for (i, b) in s.bodies.iter().enumerate().filter(|(_, b)| b.visible) {
            let [x, y] = b.pos(c, scale);
            let r = b.size * scale;
            if i == s.selected {
                draw.add_circle([x, y], r + 8., TEAL).thickness(1.6).build();
            }
            if s.labels {
                let width = ui.calc_text_size(&b.name)[0];
                draw.add_text(
                    [x - width / 2., y + r + 13.],
                    if i == s.selected {
                        TEAL
                    } else {
                        [0.78, 0.84, 0.96, 1.]
                    },
                    &b.name,
                );
            }
        }
    }
}
