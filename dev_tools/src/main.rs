mod panels;
mod renderer;
mod scene;

use imgui::{Context, Key as IKey, MouseButton as IMouse};
use panels::Panels;
use renderer::Renderer;
use scene::Scene;
use std::time::Instant;
use veyra::{Canvas, Game, Input, Key, MouseButton, WindowConfig, run_game};

struct Lab {
    ctx: Context,
    renderer: Renderer,
    scene: Scene,
    panels: Panels,
    last: Instant,
}

impl Lab {
    fn new() -> Self {
        let mut ctx = Context::create();
        ctx.set_ini_filename(None);
        ctx.set_log_filename(None);
        ctx.io_mut()
            .config_flags
            .insert(imgui::ConfigFlags::NAV_ENABLE_KEYBOARD);
        panels::theme(&mut ctx);
        let renderer = Renderer::new(&mut ctx);
        Self {
            ctx,
            renderer,
            scene: Scene::default(),
            panels: Panels::default(),
            last: Instant::now(),
        }
    }
}

impl Game for Lab {
    fn update(&mut self, dt: f32, input: &Input) {
        let now = Instant::now();
        let elapsed = now - self.last;
        self.last = now;
        self.panels.record(elapsed.as_secs_f32() * 1000.);
        let io = self.ctx.io_mut();
        io.update_delta_time(elapsed);
        io.add_mouse_pos_event([input.mouse_x(), input.mouse_y()]);
        for (src, dst) in [
            (MouseButton::Left, IMouse::Left),
            (MouseButton::Right, IMouse::Right),
            (MouseButton::Middle, IMouse::Middle),
        ] {
            if input.is_mouse_just_pressed(src) && !input.is_mouse_down(src) {
                io.add_mouse_button_event(dst, true);
            }
            io.add_mouse_button_event(dst, input.is_mouse_down(src));
        }
        io.add_mouse_wheel_event([input.scroll_x(), input.scroll_y()]);
        let ctrl = input.is_key_down(Key::ControlLeft) || input.is_key_down(Key::ControlRight);
        io.add_key_event(IKey::ModCtrl, ctrl);
        io.add_key_event(
            IKey::ModShift,
            input.is_key_down(Key::ShiftLeft) || input.is_key_down(Key::ShiftRight),
        );
        for (k, i) in [
            (Key::Backspace, IKey::Backspace),
            (Key::Enter, IKey::Enter),
            (Key::Delete, IKey::Delete),
            (Key::Tab, IKey::Tab),
            (Key::Escape, IKey::Escape),
            (Key::Space, IKey::Space),
            (Key::Left, IKey::LeftArrow),
            (Key::Right, IKey::RightArrow),
            (Key::Up, IKey::UpArrow),
            (Key::Down, IKey::DownArrow),
            (Key::A, IKey::A),
            (Key::C, IKey::C),
            (Key::V, IKey::V),
            (Key::X, IKey::X),
            (Key::Z, IKey::Z),
            (Key::Y, IKey::Y),
        ] {
            if input.is_key_just_pressed(k) && !input.is_key_down(k) {
                io.add_key_event(i, true);
            }
            io.add_key_event(i, input.is_key_down(k));
        }
        for ch in input.text().chars() {
            io.add_input_character(ch);
        }
        if input.is_key_just_pressed(Key::F1) {
            self.panels.show = !self.panels.show
        }
        if input.is_key_just_pressed(Key::F2) {
            self.panels.show = true;
            self.panels.demo = !self.panels.demo
        }
        if input.is_key_just_pressed(Key::F3) {
            self.panels.show = true;
            self.panels.profile = !self.panels.profile
        }
        if input.is_key_just_pressed(Key::F4) {
            self.panels.reset_layout = true;
        }
        if !io.want_capture_keyboard && input.is_key_just_pressed(Key::Space) {
            self.scene.paused = !self.scene.paused;
        }
        if !self.scene.paused {
            self.scene.advance(dt);
        }
    }
    fn frame_limit(&self, _: Option<u32>) -> Option<u32> {
        panels::LIMITS[self.panels.limit]
    }
    fn draw(&mut self, c: &mut Canvas) {
        self.ctx.io_mut().display_size = [c.width as f32, c.height as f32];
        let ui = self.ctx.frame();
        if !ui.io().want_capture_mouse {
            if ui.is_mouse_clicked(IMouse::Left) {
                self.scene.pick(c, ui.io().mouse_pos);
            }
            self.scene.zoom = (self.scene.zoom + ui.io().mouse_wheel * 0.075).clamp(0.35, 2.4);
        }
        self.panels.draw(ui, &mut self.scene, c);
        let start = Instant::now();
        self.scene.draw(c);
        self.panels.scene_ms = start.elapsed().as_secs_f32() * 1000.;
        let start = Instant::now();
        let data = self.ctx.render();
        self.panels.triangles = data.total_idx_count / 3;
        self.renderer.render(c, data);
        self.panels.ui_ms = start.elapsed().as_secs_f32() * 1000.;
    }
}

fn main() {
    run_game(
        WindowConfig::new("Veyra Dev Tools  |  Orbit Lab", 1360, 800)
            .with_target_fps(Some(120))
            .with_close_on_escape(false),
        Lab::new(),
    )
}

#[test]
fn interactive_frame() {
    let mut lab = Lab::new();
    let mut c = Canvas::new(1360, 800);
    for _ in 0..2 {
        lab.update(1. / 60., &Input::new());
        lab.draw(&mut c);
    }
    assert!(lab.panels.triangles > 0);
    let toolbar = c.pixels[10 * c.width + 30];
    lab.ctx.io_mut().add_mouse_pos_event([220., 26.]);
    lab.draw(&mut c);
    for down in [true, false] {
        lab.ctx.io_mut().add_mouse_button_event(IMouse::Left, down);
        lab.draw(&mut c);
    }
    assert!(lab.scene.paused);
    lab.panels.demo = true;
    lab.draw(&mut c);
    lab.panels.show = false;
    lab.draw(&mut c);
    assert_eq!(lab.panels.triangles, 0);
    assert_ne!(toolbar, c.pixels[10 * c.width + 30]);
}
