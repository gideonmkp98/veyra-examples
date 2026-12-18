mod art;
mod catalog;
mod desktop;
mod font;
mod performance;
use desktop::Desktop;
use std::time::Instant;

mod studio;

use studio::Studio;
use veyra::{Canvas, Color, Game, Input, WindowConfig, run_game};
const W: usize = 1160;
const H: usize = 720;
const BG: u32 = 0x172239;
const PANEL: u32 = 0x233450;
const TILE: u32 = 0x324969;
const MINT: u32 = 0x71efd0;
const WHITE: u32 = 0xfff4de;
const GOLD: u32 = 0xffc26e;
const GREY: u32 = 0xb6c9e2;
fn rect(c: &mut Canvas, x: usize, y: usize, w: usize, h: usize, color: u32) {
    for row in c.pixels.as_chunks_mut::<W>().0.iter_mut().skip(y).take(h) {
        row[x..x + w].fill(color)
    }
}
fn label(c: &mut Canvas, x: usize, y: usize, s: &str, size: usize, color: u32) {
    font::text(c, s, x as f32, y as f32, size as f32, Color::hex(color))
}
fn viewport(w: usize, h: usize) -> (usize, usize, usize, usize) {
    let scale = (w as f64 / W as f64).min(h as f64 / H as f64);
    let (a, b) = (
        ((W as f64 * scale).round() as usize).max(1),
        ((H as f64 * scale).round() as usize).max(1),
    );
    ((w - a) / 2, (h - b) / 2, a, b)
}
struct App {
    studio: Studio,
    art: art::Artwork,

    frame: Canvas,
    ui: Desktop,
    stats: performance::FrameStats,
    last: Instant,
    seconds: f32,
    size: (usize, usize),
}
impl App {
    fn new(limit: Option<u32>) -> Self {
        Self {
            art: art::Artwork::default(),
            studio: Studio::default(),
            frame: Canvas::new(W, H),
            ui: Desktop::new(limit),
            stats: performance::FrameStats::new(limit),
            last: Instant::now(),
            seconds: 0.,
            size: (W, H),
        }
    }
    fn paint(&mut self) {
        let c = &mut self.frame;
        c.pixels.fill(art::CLEAR);
        self.ui.draw(c, &self.studio, self.seconds, &self.stats);
    }
}
impl Game for App {
    fn frame_limit(&self, _configured: Option<u32>) -> Option<u32> {
        self.ui.limit
    }
    fn update(&mut self, _dt: f32, input: &Input) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(1.0);
        self.last = now;
        self.stats.record(now);
        self.seconds += dt;
        let (ox, oy, w, h) = viewport(self.size.0, self.size.1);
        let (mx, my) = input.mouse_pos();
        let x = (mx - ox as f32) * W as f32 / w as f32;
        let y = (my - oy as f32) * H as f32 / h as f32;
        self.ui.tick(&mut self.studio, dt);
        self.ui.input(&mut self.studio, input, x, y);
        self.stats.set_limit(self.ui.limit);
    }
    fn draw(&mut self, c: &mut Canvas) {
        self.size = (c.width, c.height);
        self.paint();
        self.art.present(c, &self.frame, &self.ui, &self.studio);
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let limit = match performance::parse_args(&args) {
        Ok(performance::Launch::Run(limit)) => limit,
        Ok(performance::Launch::Help) => {
            println!("Byte Club / --fps 1..1000 of unlimited");
            return;
        }
        Err(msg) => {
            eprintln!("{msg}");
            std::process::exit(2)
        }
    };
    run_game(
        WindowConfig::new("Byte Club | Veyra", W as u32, H as u32)
            .with_target_fps(limit)
            .with_close_on_escape(false),
        App::new(limit),
    );
}

#[test]
fn widescreen() {
    let mut app = App::new(Some(144));
    for (w, h) in [(1280, 720), (2560, 1440), (3440, 1440)] {
        let mut c = Canvas::new(w, h);
        app.ui.screen = desktop::Screen::Menu;
        app.draw(&mut c);
        assert_ne!(c.pixels[h / 2 * w], BG);
        assert_ne!(c.pixels[h / 2 * w + w - 1], BG);
        app.ui.screen = desktop::Screen::Office;
        app.draw(&mut c);
        assert_eq!(c.pixels[0], 0x101a32);
        assert_eq!(c.pixels[h * w - 1], 0x101a32);
        app.seconds += 0.1;
        app.draw(&mut c);
        assert_ne!(c.pixels[h / 2 * w], BG);
    }
}
