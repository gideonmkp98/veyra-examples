#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod font;
mod sim;
mod ui;
use serde::{Deserialize, Serialize};
use sim::*;
use std::path::PathBuf;
use ui::*;
use veyra::{Canvas, Game, Input, Key, MouseButton, PixelViewport, WindowConfig, run_game};
const W: usize = 576;
const H: usize = 324;

#[derive(Clone, Copy, Debug, PartialEq, Default)]
enum Page {
    #[default]
    Dev,
    Map,
    Place(usize),
    Launch,
    Play(bool),
    Market,
    Ledger,
    Mail,
    Archive,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Action {
    Go(Page),
    Edit,
    Tap(usize),
    Select(usize),
    Start,
    Point(usize, i32),
    Work,
    Cut,
    Demo,
    Test(usize),
    Job,
    Buy(usize),
    Price,
    Channel,
    Publish,
    Patch,
    Port,
    Prev,
    Next,
    Home,
}
use Action::*;
use Page::*;
#[derive(Default, Serialize, Deserialize)]
struct Save {
    studio: Studio,
    draft: Build,
    settings: Option<([i32; 5], usize, usize)>,
}
impl Save {
    fn path() -> PathBuf {
        std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".pixel-office-95.json")
    }
    fn load(path: &std::path::Path) -> Result<Self, String> {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let save: Self = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        let s = &save.studio;
        if std::iter::once(&save.draft)
            .chain(&s.current)
            .chain(s.archive.iter().map(|r| &r.build))
            .any(|b| {
                b.genre >= 3
                    || b.theme >= 3
                    || b.crowd >= 3
                    || b.feature >= 4
                    || b.system >= 2
                    || b.mech >= 2
            })
            || s.archive.iter().any(|r| r.channel >= 3)
        {
            return Err("Ongeldige save".into());
        }
        Ok(save)
    }
    fn store(&self, path: &std::path::Path) -> std::io::Result<()> {
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(self)?)?;
        std::fs::rename(tmp, path)
    }
}
struct Office {
    save: Save,
    ui: Ui,
    page: Page,
    editing: bool,
    plan: [i32; 5],
    price: usize,
    channel: usize,
    index: usize,
    elapsed: f32,
    round: Round,
    view: PixelViewport,
    save_error: bool,
    protected: bool,
}
impl Office {
    fn new(save: Save) -> Self {
        let (plan, price, channel) = save
            .settings
            .filter(|(p, a, b)| {
                *a < 3
                    && *b < 3
                    && p.iter().all(|n| (0..=5).contains(n))
                    && p.iter().sum::<i32>() <= 5
            })
            .unwrap_or(([2, 1, 1, 1, 0], 1, 0));
        let index = save.studio.archive.len().saturating_sub(1);
        Self {
            save,
            ui: Ui::new(),
            page: Dev,
            editing: false,
            plan,
            price,
            channel,
            index,
            elapsed: 0.,
            round: Round::default(),
            view: PixelViewport::new(W, H, W * 2, H * 2),
            save_error: false,
            protected: false,
        }
    }
    fn persist(&mut self) {
        self.save.settings = Some((self.plan, self.price, self.channel));
        self.save_error = self.protected || self.save.store(&Save::path()).is_err()
    }
    fn act(&mut self, a: Action) {
        let s = &mut self.save.studio;
        let b = &mut self.save.draft;
        self.editing = false;
        match a {
            Go(p) => {
                self.page = p;
                self.round = Round::default();
                if p == Mail {
                    self.index = 0
                }
                if p == Archive {
                    self.index = s.archive.len().saturating_sub(1)
                }
                return;
            }
            Home => {
                self.page = Dev;
                return;
            }
            Tap(i) => {
                let Page::Play(old) = self.page else { return };
                let b = if old {
                    &mut s.archive[self.index].build
                } else {
                    s.current.as_mut().unwrap()
                };
                self.round.tap(b.genre, i);
                if self.round.won && !old && !b.played {
                    b.work[3] += 1;
                    b.played = true;
                    s.note("EIGEN TEST / EEN BUG GEVONDEN EN OPGELOST. +1 TESTPUNT.");
                } else {
                    return;
                }
            }
            Edit => {
                self.editing = true;
                return;
            }
            Select(i) => match i {
                0 => b.genre = (b.genre + 1) % 3,
                1 => b.theme = (b.theme + 1) % 3,
                2 => b.crowd = (b.crowd + 1) % 3,
                3 => b.mech = 1 - b.mech,
                4 => b.feature = (b.feature + 1) % 4,
                _ => b.system = 1 - b.system,
            },
            Start => {
                if b.title.trim().is_empty() {
                    b.title = "UNTITLED".into()
                }
                s.start(b.clone());
                self.plan = [2, 1, 1, 1, 0]
            }
            Point(i, n) => {
                if self.plan[i] + n >= 0 && (n < 0 || self.plan.iter().sum::<i32>() < 5) {
                    self.plan[i] += n
                }
            }
            Work => {
                s.plan(self.plan);
            }
            Demo => s.demo(),
            Cut => {
                if let Some(b) = &mut s.current {
                    b.feature = 0;
                    b.cut = b.tested[0]
                }
            }
            Test(i) => {
                s.visit(i);
                self.index = 0;
                self.page = Mail
            }
            Job => s.job(),
            Buy(i) => s.buy(i),
            Price => {
                self.price = (self.price + 1) % 3;
            }
            Channel => {
                self.channel = (self.channel + 1) % 3;
            }
            Publish => {
                s.publish(PRICE[self.price], self.channel);
                self.index = s.archive.len().saturating_sub(1);
                self.page = Archive;
                *b = Build {
                    title: format!("PROJECT {}", s.archive.len() + 1),
                    ..Default::default()
                }
            }
            Patch => s.patch(self.index),
            Port => {
                s.port(self.index);
                self.plan = [2, 1, 1, 1, 0];
                self.page = Dev
            }
            Prev => {
                self.index = self.index.saturating_sub(1);
                return;
            }
            Next => {
                self.index += 1;
                return;
            }
        }
        self.persist()
    }
}
impl Game for Office {
    fn update(&mut self, dt: f32, input: &Input) {
        self.elapsed += dt;
        self.round.time += dt;
        self.ui.mouse = self
            .view
            .window_to_canvas(input.mouse_vec())
            .map(|p| (p.x as i32, p.y as i32));
        if self.editing {
            let name = &mut self.save.draft.title;
            if input.is_key_just_pressed(Key::Backspace) {
                name.pop();
            }
            for ch in input
                .text()
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || " -!".contains(*c))
            {
                if name.len() < 18 {
                    name.push(ch.to_ascii_uppercase())
                }
            }
            if input.is_key_just_pressed(Key::Enter)
                || input.is_key_just_pressed(Key::Escape)
                || input.is_mouse_just_pressed(MouseButton::Left)
            {
                self.editing = false;
                self.persist()
            }
        } else if input.is_key_just_pressed(Key::Escape) {
            self.act(Home);
            return;
        }
        if input.is_mouse_just_pressed(MouseButton::Left)
            && let Some(a) = self.ui.hit()
        {
            self.act(a)
        }
    }
    fn draw(&mut self, c: &mut Canvas) {
        self.paint();
        self.view = self.ui.c.present_to(c, veyra::Color::hex(0x100e23))
    }
}
fn main() {
    let save = Save::load(&Save::path());
    let protected = save.is_err();
    let mut app = Office::new(save.unwrap_or_default());
    app.protected = protected;
    app.save_error = protected;
    run_game(
        WindowConfig::new("Pixel Office | 1995", 1152, 648)
            .with_close_on_escape(false)
            .with_target_fps(Some(60)),
        app,
    )
}
#[cfg(test)]
mod tests;

struct Round {
    time: f32,
    step: usize,
    lights: u16,
    won: bool,
}
impl Default for Round {
    fn default() -> Self {
        Self {
            time: 0.,
            step: 0,
            lights: 0b110_101_011,
            won: false,
        }
    }
}
impl Round {
    fn tap(&mut self, genre: usize, i: usize) {
        match genre {
            0 => {
                self.step += 1;
                self.won = self.step == 8;
            }
            1 => {
                for j in 0usize..9 {
                    if (i / 3).abs_diff(j / 3) + (i % 3).abs_diff(j % 3) <= 1 {
                        self.lights ^= 1 << j
                    }
                }
                self.won = self.lights == 0
            }
            _ => {
                if i == [1, 0, 1][self.step] {
                    self.step += 1
                } else {
                    self.step = 0
                }
                self.won = self.step == 3
            }
        }
    }
}
