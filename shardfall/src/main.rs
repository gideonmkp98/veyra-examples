mod art;
mod battle;
mod font;
mod view;
use battle::{Battle, Kind, inside};
use veyra::{Canvas, Game, Input, Key, MouseButton, Vec2 as V, WindowConfig, run_game};

struct App {
    art: art::Art,
    frame: Canvas,
    scale: f32,
    offset: V,
    mouse: V,
    battle: Option<Battle>,
    paused: bool,
    elapsed: f32,
}
impl App {
    fn new() -> Self {
        Self {
            art: art::Art::new(),
            frame: Canvas::new(1280, 720),
            scale: 1.,
            offset: V::ZERO,
            mouse: V::ZERO,
            battle: None,
            paused: false,
            elapsed: 0.,
        }
    }
}
impl Game for App {
    fn update(&mut self, dt: f32, input: &Input) {
        self.mouse = (input.mouse_vec() - self.offset) / self.scale;
        let pressed = |k| input.is_key_just_pressed(k);
        let click = input.is_mouse_just_pressed(MouseButton::Left);
        if pressed(Key::Escape) {
            self.battle = None;
            self.paused = false;
            return;
        }
        let Some(b) = &mut self.battle else {
            for (i, key) in [Key::Digit1, Key::Digit2].into_iter().enumerate() {
                if pressed(key) || (click && view::hover(self.mouse, i)) {
                    self.battle = Some(Battle::new([Kind::Kiro, Kind::Vesper][i]));
                    self.elapsed = 0.;
                }
            }
            return;
        };
        if b.winner().is_some() {
            if pressed(Key::Enter) || click {
                self.battle = None;
            }
            return;
        }
        if pressed(Key::P) {
            self.paused = !self.paused;
        }
        if self.paused {
            return;
        }
        let mut aim = inside(V::new(self.mouse.x, (self.mouse.y - 360.) / view::DEPTH));
        if b.units[0].alive() {
            if input.is_mouse_down(MouseButton::Right) || click {
                b.goal = Some(aim);
            }
            if pressed(Key::Space) {
                b.goal = None;
            }
            // Translate aiming at a sprite's torso to the ground beneath it.
            for u in &b.units {
                if u.alive()
                    && u.team == 1
                    && (view::project(u.pos) - V::new(0., view::height(u.kind) * 0.45))
                        .distance_to(self.mouse)
                        < 32.
                {
                    aim = u.pos;
                    break;
                }
            }
            for (i, key) in [Key::Q, Key::W, Key::E, Key::R].into_iter().enumerate() {
                if pressed(key) {
                    b.cast(0, i, aim);
                }
            }
        }
        const STEP: f32 = 1. / 60.;
        self.elapsed += dt.min(0.1);
        while self.elapsed >= STEP {
            b.tick(STEP, false);
            self.elapsed -= STEP;
        }
    }
    fn draw(&mut self, c: &mut Canvas) {
        let f = &mut self.frame;
        f.pixels.copy_from_slice(&self.art.map);
        if let Some(b) = &self.battle {
            view::play(f, &self.art, b, self.paused);
        } else {
            view::menu(f, &self.art, self.mouse);
        }
        self.scale = (c.width as f32 / 1280.).min(c.height as f32 / 720.);
        let w = (1280. * self.scale).round() as usize;
        let h = (720. * self.scale).round() as usize;
        let x = (c.width - w) / 2;
        let y = (c.height - h) / 2;
        self.offset = V::new(x as f32, y as f32);
        if w == 1280 && h == 720 && c.width == w && c.height == h {
            c.pixels.copy_from_slice(&f.pixels);
            return;
        }
        c.clear(veyra::Color::hex(0x06121d));
        for j in 0..h {
            let row = j * 720 / h * 1280;
            let start = (y + j) * c.width + x;
            for (i, p) in c.pixels[start..start + w].iter_mut().enumerate() {
                *p = f.pixels[row + i * 1280 / w];
            }
        }
    }
}
fn main() {
    run_game(
        WindowConfig::new("Shardfall | Veyra", 1280, 720)
            .with_target_fps(Some(60))
            .with_close_on_escape(false),
        App::new(),
    );
}

#[test]
#[ignore = "write a gameplay screenshot"]
fn preview() {
    let mut a = App::new();
    let mut c = Canvas::new(1280, 720);
    let mut b = Battle::new(Kind::Kiro);
    for _ in 0..335 {
        b.tick(1. / 60., true);
    }
    a.battle = Some(b);
    a.draw(&mut c);
    let mut e = png::Encoder::new(std::fs::File::create("preview.png").unwrap(), 1280, 720);
    e.set_color(png::ColorType::Rgb);
    e.write_header()
        .unwrap()
        .write_image_data(
            &c.pixels
                .iter()
                .flat_map(|x| [(*x >> 16) as u8, (*x >> 8) as u8, *x as u8])
                .collect::<Vec<_>>(),
        )
        .unwrap();
}
