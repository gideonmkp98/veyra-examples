mod panels;
mod scene;

use panels::Panels;
use scene::Scene;
use std::time::Instant;
use veyra::devtools::{CanvasRenderer, context, feed_input};
use veyra::imgui::{Context, MouseButton as IMouse};
use veyra::{Canvas, Game, Input, Key, WindowConfig, run_game};

struct Lab {
    ctx: Context,
    renderer: CanvasRenderer,
    scene: Scene,
    panels: Panels,
    last: Instant,
}

impl Lab {
    fn new() -> Self {
        let mut ctx = context();
        panels::theme(&mut ctx);
        let renderer = CanvasRenderer::new(&mut ctx);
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
        io.display_framebuffer_scale = [input.window_scale_factor(); 2];
        feed_input(io, input);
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
        let io = self.ctx.io_mut();
        let [sx, sy] = io.display_framebuffer_scale;
        io.display_size = [c.width as f32 / sx, c.height as f32 / sy];
        let ui = self.ctx.frame();
        if !ui.io().want_capture_mouse {
            if ui.is_mouse_clicked(IMouse::Left) {
                let [x, y] = ui.io().mouse_pos;
                self.scene.pick(c, [x * sx, y * sy]);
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
        self.renderer.render(c, data, None);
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
