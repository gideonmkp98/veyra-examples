#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod art;
mod farm;
mod menu;
mod scene;
mod settings;
use menu::Menu;
mod ui;
use ab_glyph::FontRef;
use art::Art;
use farm::*;
use ui::{Cursor, inside};
use veyra::{Canvas, Game, Input, Key, MouseButton, PixelViewport, WindowConfig, run_game};

struct Getij {
    menu: Menu,
    art: Art,
    world: Canvas,
    font: FontRef<'static>,
    farm: Farm,
    view: PixelViewport,
    mouse: Cursor,
    drag: Option<bool>,
}
impl Getij {
    fn new() -> Self {
        Self {
            menu: Menu::new(),
            art: Art::new(),
            world: Canvas::new(432, 240),
            font: FontRef::try_from_slice(include_bytes!(
                "../assets/assets_premium_preview/user_interfaces/fonts/roboto/Roboto-Bold.ttf"
            ))
            .unwrap(),
            farm: Farm {
                mode: Mode::Title,
                ..Farm::default()
            },
            view: PixelViewport::new(432, 240, 1296, 720),
            mouse: (-1, -1),
            drag: None,
        }
    }
}
impl Game for Getij {
    fn exit_requested(&self) -> bool {
        self.menu.exit_requested
    }

    fn window_changed(&mut self, width: u32, height: u32, focused: bool) {
        self.view = PixelViewport::with_mode(
            self.world.width,
            self.world.height,
            width as usize,
            height as usize,
            settings::scale_mode(self.menu.settings.fit),
        );
        if !focused {
            self.drag = None;
        }
    }

    fn frame_limit(&self, _: Option<u32>) -> Option<u32> {
        Some(self.menu.settings.fps)
    }
    fn update(&mut self, dt: f32, input: &Input) {
        let m = self
            .view
            .window_to_canvas(input.mouse_vec())
            .map_or((-1, -1), |p| (p.x as i32, p.y as i32));
        let prev = self.mouse;
        self.mouse = m;
        let click = input.is_mouse_just_pressed(MouseButton::Left);
        let key = |k| input.is_key_just_pressed(k);
        let f = &mut self.farm;
        if matches!(
            f.mode,
            Mode::Title | Mode::Pause | Mode::Help | Mode::Options | Mode::Restart | Mode::Quit
        ) {
            self.drag = None;
            if f.mode == Mode::Title && !self.menu.session {
                f.time += dt;
            }
            self.menu.update(f, input, m, m != prev, click);
            return;
        }
        if f.mode != Mode::Play {
            self.drag = None;
            let resume = key(Key::Enter) || click && inside(m, 154, 172, 124, 21);
            if f.mode == Mode::Finish {
                if resume {
                    *f = Farm::default();
                }
            } else if resume || key(Key::Escape) || key(Key::B) {
                f.mode = Mode::Play;
            } else if click && f.mode == Mode::Shop {
                for i in 0..3 {
                    if inside(m, 116, 81 + i * 29, 200, 26) {
                        f.buy(i as usize);
                    }
                }
            }
            return;
        }
        if key(Key::Escape) || click && inside(m, 398, 8, 26, 26) {
            self.menu.selected = 0;
            f.mode = Mode::Pause;
            return;
        }
        if key(Key::B) || click && inside(m, 308, 202, 56, 30) {
            f.mode = Mode::Shop;
            return;
        }
        for (i, k) in [Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4]
            .into_iter()
            .enumerate()
        {
            if key(k) || click && inside(m, 71 + 57 * i as i32, 205, 56, 24) {
                f.seed = i;
            }
        }
        if input.is_mouse_just_pressed(MouseButton::Right) {
            self.drag = None;
            f.queue.clear();
        }
        if !input.is_mouse_down(MouseButton::Left) {
            self.drag = None;
        }
        if click {
            self.drag = field(m.0, m.1).map(|i| f.plots[i].is_none());
            if let Some(i) = field(m.0, m.1) {
                f.enqueue(i);
            }
        } else if let Some(sowing) = self.drag
            && prev != m
            && prev.0 >= 0
            && m.0 >= 0
        {
            let (dx, dy) = (m.0 - prev.0, m.1 - prev.1);
            let n = dx.abs().max(dy.abs());
            for j in 1..=n {
                if let Some(i) = field(prev.0 + j * dx / n, prev.1 + j * dy / n)
                    && (if sowing {
                        f.plots[i].is_none()
                    } else {
                        f.plots[i].is_some_and(|p| p.growth >= 1.)
                    })
                {
                    f.enqueue(i);
                }
            }
        }
        f.tick(dt);
    }
    fn draw(&mut self, c: &mut Canvas) {
        scene::scene(
            &mut self.world,
            &self.art,
            &self.farm,
            if self.farm.mode == Mode::Play {
                field(self.mouse.0, self.mouse.1)
            } else {
                None
            },
            self.menu.settings.effects,
        );
        let list = ui::hud(
            &mut self.world,
            &self.art,
            &self.farm,
            self.mouse,
            &self.menu,
        );
        self.view = settings::present(&self.world, c, self.menu.settings.fit);
        ui::labels(c, self.view, &self.font, list);
    }
}
fn main() {
    run_game(
        WindowConfig::new("Getij  |  Veyra", 1296, 720).with_close_on_escape(false),
        Getij::new(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render() {
        let mut g = Getij::new();
        let mut c = Canvas::new(1296, 720);
        for (i, mode) in [
            Mode::Play,
            Mode::Shop,
            Mode::Pause,
            Mode::Finish,
            Mode::Title,
            Mode::Options,
            Mode::Help,
            Mode::Restart,
            Mode::Quit,
        ]
        .into_iter()
        .enumerate()
        {
            g.farm.mode = mode;
            if i > 0 && i < 4 {
                g.farm.day = if i == 1 { 1 } else { 5 };
            }
            if i >= 4 {
                g.farm.day = 0;
            }
            g.draw(&mut c);
            assert!(c.pixels.windows(2).any(|p| p[0] != p[1]));
            if let Ok(dir) = std::env::var("GETIJ_PREVIEW") {
                let mut data = b"P6\n1296 720\n255\n".to_vec();
                for p in &c.pixels {
                    data.extend_from_slice(&p.to_be_bytes()[1..]);
                }
                std::fs::write(format!("{dir}/getij{i}.ppm"), data).unwrap();
            }
        }
    }
}
