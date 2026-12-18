mod computer;
mod controls;
mod project;
#[cfg(test)]
mod tests;
mod views;
use crate::{
    BG, GOLD, GREY, MINT, PANEL, TILE, W, WHITE,
    catalog::*,
    label, performance, rect,
    studio::{Phase, Release, Studio},
};
use veyra::{Canvas, Input, Key, MouseButton};
const SPEED: [u32; 3] = [1, 2, 4];
#[derive(Default, Copy, Clone, PartialEq, Debug)]
enum Page {
    #[default]
    Projects,
    Market,
    Accounts,
    Shop,
}

#[derive(Default, Copy, Clone, PartialEq, Debug)]
pub enum Screen {
    #[default]
    Menu,
    Help,
    Performance,
    Office,
    Computer,
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Action {
    Go(Screen),
    Resume,
    Start(GameSpec),
    Schedule(Task),
    Publish,
    NextProject,
    Tab(Page),
    Speed(usize),
    Pause,
    Cancel,
    Buy(Upgrade),
    Load(i32),
    Stats,
    CycleLimit,
}
use Action::*;
use Screen::*;
#[derive(Default)]
pub struct Desktop {
    pub screen: Screen,
    pub limit: Option<u32>,
    pub covers: Vec<(usize, usize, usize)>,
    resume: Option<Screen>,
    page: Page,
    speed: usize,
    paused: bool,
    hover: Option<Action>,
    buttons: Vec<(usize, usize, usize, usize, Action)>,
    count: usize,
    show_stats: bool,
}

impl Desktop {
    pub fn new(limit: Option<u32>) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    pub fn tick(&self, studio: &mut Studio, dt: f32) {
        if matches!(self.screen, Office | Computer) && !self.paused {
            studio.advance(dt * SPEED[self.speed] as f32);
        }
    }

    fn act(&mut self, studio: &mut Studio, action: Action) {
        match action {
            Go(screen) => {
                if matches!(self.screen, Computer | Office) {
                    self.resume = Some(self.screen)
                }
                if screen == Computer && self.screen == Office {
                    self.page = Page::Projects;
                }
                self.screen = screen;
                if screen == Performance {
                    self.count = 500
                }
            }
            Resume => self.screen = self.resume.unwrap_or(Office),
            Tab(page) => {
                self.page = page;
                self.screen = Computer
            }
            Start(game) => studio.start(game),
            Schedule(task) => studio.schedule(task),
            Publish => studio.publish(),
            NextProject => {
                if studio.finished() {
                    self.paused = false;
                    self.speed = 0;
                }
                studio.next_project();
            }
            Pause => self.paused = !self.paused,
            Speed(i) => {
                self.speed = i;
                self.paused = false
            }
            Cancel => studio.cancel(),
            Buy(item) => studio.buy(item),
            Load(n) => self.count = (self.count as i32 + n).clamp(0, 20000) as usize,
            Stats => self.show_stats = !self.show_stats,
            CycleLimit => {
                self.limit = match self.limit {
                    None => Some(60),
                    Some(current) => [60, 90, 120, 144, 165, 240, 360]
                        .into_iter()
                        .find(|&fps| fps > current),
                }
            }
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<Action> {
        self.buttons
            .iter()
            .rev()
            .find(|&&(l, t, w, h, _)| {
                (l as f32..(l + w) as f32).contains(&x) && (t as f32..(t + h) as f32).contains(&y)
            })
            .map(|b| b.4)
    }

    pub fn input(&mut self, studio: &mut Studio, input: &Input, x: f32, y: f32) {
        self.hover = self.hit(x, y);
        let key = |k| input.is_key_just_pressed(k);
        let action = if key(Key::Escape) || key(Key::Tab) {
            match self.screen {
                Computer if key(Key::Escape) => Some(Go(Office)),
                Menu => self.resume.map(Go),
                _ => Some(Go(Menu)),
            }
        } else if input.is_mouse_just_pressed(MouseButton::Left) {
            self.hover
        } else {
            match self.screen {
                Menu if key(Key::Enter) => Some(Resume),
                Performance => {
                    let step = if input.is_key_down(Key::ShiftLeft)
                        || input.is_key_down(Key::ShiftRight)
                    {
                        1000
                    } else {
                        100
                    };
                    if key(Key::Left) {
                        Some(Load(-step))
                    } else if key(Key::Right) {
                        Some(Load(step))
                    } else if key(Key::Up) {
                        Some(Load(1))
                    } else if key(Key::Down) {
                        Some(Load(-1))
                    } else {
                        None
                    }
                }
                Computer | Office => [
                    (Key::Space, Pause),
                    (Key::P, Pause),
                    (Key::Digit1, Speed(0)),
                    (Key::Digit2, Speed(1)),
                    (Key::Digit3, Speed(2)),
                    (Key::H, Go(Help)),
                    (
                        Key::E,
                        Go(if self.screen == Office {
                            Computer
                        } else {
                            Office
                        }),
                    ),
                    (Key::F3, Stats),
                ]
                .into_iter()
                .find(|(k, _)| key(*k))
                .map(|p| p.1),
                _ => None,
            }
        };
        if let Some(a) = action {
            self.act(studio, a)
        }
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        studio: &Studio,
        t: f32,
        stats: &performance::FrameStats,
    ) {
        self.buttons.clear();
        self.covers.clear();
        if self.screen == Performance {
            self.benchmark(canvas, t, stats);
            return;
        }
        self.playfield(canvas, studio, t, stats);
    }
}
