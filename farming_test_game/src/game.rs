use crate::{art, scene};
use veyra::{Canvas, Game, Input, Key};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crop {
    Wheat,
    Cabbage,
    Carrot,
}
impl Crop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Wheat => "WHEAT",
            Self::Cabbage => "CABBAGE",
            Self::Carrot => "CARROT",
        }
    }
    pub fn seconds(self) -> f32 {
        match self {
            Self::Wheat => 12.,
            Self::Cabbage => 18.,
            Self::Carrot => 24.,
        }
    }
    pub fn value(self) -> u32 {
        match self {
            Self::Wheat => 10,
            Self::Cabbage => 18,
            Self::Carrot => 25,
        }
    }
    pub fn index(self) -> i32 {
        match self {
            Self::Wheat => 0,
            Self::Cabbage => 1,
            Self::Carrot => 2,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Plot {
    pub u: f32,
    pub v: f32,
    pub crop: Option<Crop>,
    pub watered: bool,
    pub age: f32,
}
impl Plot {
    pub fn ready(&self) -> bool {
        self.crop.is_some_and(|c| self.age >= c.seconds())
    }
}
#[derive(Default)]
pub struct Controls {
    pub x: f32,
    pub y: f32,
    pub action: bool,
    pub sleep: bool,
    pub help: bool,
    pub pause: bool,
    pub seed: Option<Crop>,
}
pub struct State {
    pub u: f32,
    pub v: f32,
    pub plots: Vec<Plot>,
    pub seed: Crop,
    pub day: u32,
    pub clock: f32,
    pub time: f32,
    pub coins: u32,
    pub harvested: u32,
    pub help: bool,
    pub paused: bool,
    pub message: &'static str,
    pub message_time: f32,
    pub flash: f32,
}
impl State {
    pub fn new() -> Self {
        Self {
            u: 6.7,
            v: 6.5,
            plots: (7..11)
                .flat_map(|u| {
                    (6..10).map(move |v| Plot {
                        u: u as f32,
                        v: v as f32,
                        crop: None,
                        watered: false,
                        age: 0.,
                    })
                })
                .collect(),
            seed: Crop::Wheat,
            day: 1,
            clock: 0.,
            time: 0.,
            coins: 0,
            harvested: 0,
            help: true,
            paused: false,
            message: "WELCOME TO WILLOWBROOK",
            message_time: 4.,
            flash: 0.,
        }
    }
    pub fn target(&self) -> Option<usize> {
        self.plots
            .iter()
            .enumerate()
            .map(|(i, p)| (i, (self.u - p.u - 0.5).hypot(self.v - p.v - 0.5)))
            .filter(|(_, d)| *d < 1.25)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    pub fn near_home(&self) -> bool {
        (self.u - 2.4).hypot(self.v - 4.6) < 1.6
    }
    pub fn hint(&self) -> String {
        if self.near_home() {
            return "N / SLEEP UNTIL TOMORROW".into();
        }
        if let Some(i) = self.target() {
            let p = self.plots[i];
            if let Some(c) = p.crop {
                if p.ready() {
                    format!("E / HARVEST {} +{}G", c.name(), c.value())
                } else if !p.watered {
                    "E / WATER THIS CROP".into()
                } else {
                    format!("GROWING / {} SECONDS", (c.seconds() - p.age).ceil() as u32)
                }
            } else {
                format!("E / PLANT {}", self.seed.name())
            }
        } else {
            "WALK TO THE SOIL BEDS TO PLANT".into()
        }
    }
    fn say(&mut self, message: &'static str) {
        self.message = message;
        self.message_time = 2.5;
        self.flash = 0.5;
    }
    fn act(&mut self) {
        let Some(i) = self.target() else {
            self.say("MOVE CLOSER TO A SOIL BED");
            return;
        };
        let p = &mut self.plots[i];
        if p.crop.is_none() {
            p.crop = Some(self.seed);
            p.watered = false;
            p.age = 0.;
            self.say("PLANTED / PRESS E AGAIN TO WATER");
        } else if p.ready() {
            self.coins += p.crop.unwrap().value();
            self.harvested += 1;
            p.crop = None;
            p.watered = false;
            p.age = 0.;
            if self.harvested == 8 {
                self.coins += 100;
                self.say("FIRST HARVEST COMPLETE / BONUS 100G");
            } else {
                self.say("HARVEST SOLD / PLANT SOMETHING NEW");
            }
        } else if !p.watered {
            p.watered = true;
            self.say("WATERED / WATCH IT GROW");
        } else {
            self.say("STILL GROWING / TRY ANOTHER BED");
        }
    }
    fn grow(&mut self, dt: f32) {
        for p in &mut self.plots {
            if p.watered
                && let Some(c) = p.crop
            {
                p.age = (p.age + dt).min(c.seconds());
            }
        }
    }
    pub fn tick(&mut self, dt: f32, ctl: Controls) {
        if ctl.help {
            self.help = !self.help;
            return;
        }
        if ctl.pause {
            self.paused = !self.paused;
            return;
        }
        if self.help || self.paused {
            return;
        }
        if let Some(seed) = ctl.seed {
            self.seed = seed;
        }
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        self.time += dt;
        self.clock += dt;
        self.message_time = (self.message_time - dt).max(0.);
        self.flash = (self.flash - dt).max(0.);
        if self.clock >= 120. {
            self.clock -= 120.;
            self.day += 1;
            self.say("A NEW DAY ON THE FARM");
        }
        self.grow(dt);
        // Convert screen-relative motion to isometric ground coordinates.
        let length = ctl.x.hypot(ctl.y).max(1.);
        let dx = ctl.x / length * 42. * dt;
        let dy = ctl.y / length * 42. * dt;
        let du = dx / 36. + dy / 16.;
        let dv = dy / 16. - dx / 36.;
        let steps = ((du.abs().max(dv.abs()) / 0.1).ceil() as usize).max(1);
        for _ in 0..steps {
            let u = self.u + du / steps as f32;
            if walkable(u, self.v) {
                self.u = u;
            }
            let v = self.v + dv / steps as f32;
            if walkable(self.u, v) {
                self.v = v;
            }
        }
        if ctl.action {
            self.act();
        }
        if ctl.sleep {
            if self.near_home() {
                self.grow(120.);
                self.day += 1;
                self.clock = 0.;
                self.say("GOOD MORNING / CHECK YOUR CROPS");
            } else {
                self.say("GO TO THE FRONT DOOR TO SLEEP");
            }
        }
    }
}
fn walkable(u: f32, v: f32) -> bool {
    if !(0.65..=11.35).contains(&u) || !(0.65..=11.35).contains(&v) {
        return false;
    }
    if (1.1..4.6).contains(&u) && (1.2..4.35).contains(&v) {
        return false;
    }
    if (0.8..4.15).contains(&u) && (6.8..10.15).contains(&v) {
        return false;
    }
    if (6.8..8.95).contains(&u) && (2.8..4.1).contains(&v) {
        return false;
    }
    for (tu, tv) in [(1.2, 0.8), (5.5, 0.8), (8., 1.), (10., 1.4), (10.8, 3.2)] {
        if (u - tu).hypot(v - tv) < 0.4 {
            return false;
        }
    }
    true
}
pub struct Farm {
    pub state: State,
    frame: Canvas,
    performance: crate::performance::FrameStats,
}
impl Farm {
    pub fn new(limit: Option<u32>) -> Self {
        Self {
            state: State::new(),
            frame: Canvas::new(480, 320),
            performance: crate::performance::FrameStats::new(limit),
        }
    }
}
impl Game for Farm {
    fn update(&mut self, dt: f32, input: &Input) {
        let down = |k| input.is_key_down(k);
        let pressed = |k| input.is_key_just_pressed(k);
        let seed = if pressed(Key::Digit1) {
            Some(Crop::Wheat)
        } else if pressed(Key::Digit2) {
            Some(Crop::Cabbage)
        } else if pressed(Key::Digit3) {
            Some(Crop::Carrot)
        } else {
            None
        };
        self.state.tick(
            dt,
            Controls {
                x: (down(Key::D) || down(Key::Right)) as i32 as f32
                    - (down(Key::A) || down(Key::Left)) as i32 as f32,
                y: (down(Key::S) || down(Key::Down)) as i32 as f32
                    - (down(Key::W) || down(Key::Up)) as i32 as f32,
                action: pressed(Key::E) || pressed(Key::Space),
                sleep: pressed(Key::N),
                help: pressed(Key::H) || pressed(Key::Enter),
                pause: pressed(Key::P),
                seed,
            },
        );
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        self.performance.record(std::time::Instant::now());
        scene::draw(&mut self.frame, &self.state);
        art::rect(&mut self.frame, 329., 47., 150., 12., 0xF4EBCF);
        art::text(
            &mut self.frame,
            &self.performance.label(),
            332.,
            50.,
            1.,
            0x354F45,
        );
        art::present(&self.frame, canvas);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn farm() -> State {
        let mut s = State::new();
        s.help = false;
        s
    }
    #[test]
    fn plant_water_grow_harvest() {
        let mut s = farm();
        s.u = 7.5;
        s.v = 6.5;
        s.act();
        assert_eq!(s.plots[0].crop, Some(Crop::Wheat));
        s.grow(30.);
        assert!(!s.plots[0].ready());
        s.act();
        s.grow(12.);
        assert!(s.plots[0].ready());
        s.act();
        assert_eq!(s.coins, 10);
        assert_eq!(s.harvested, 1);
        assert!(s.plots[0].crop.is_none());
    }
    #[test]
    fn goal_reward_is_paid_once() {
        let mut s = farm();
        s.u = 7.5;
        s.v = 6.5;
        for _ in 0..9 {
            s.act();
            s.act();
            s.grow(30.);
            s.act();
        }
        assert_eq!(s.coins, 190);
        assert_eq!(s.harvested, 9);
    }
    #[test]
    fn interactions_require_proximity() {
        let mut s = farm();
        s.u = 5.;
        s.v = 5.;
        s.act();
        assert!(s.plots.iter().all(|p| p.crop.is_none()));
    }
    #[test]
    fn pause_and_help_freeze_time() {
        let mut s = State::new();
        s.tick(0.1, Controls::default());
        assert_eq!(s.time, 0.);
        s.help = false;
        s.paused = true;
        s.tick(0.1, Controls::default());
        assert_eq!(s.time, 0.);
    }
    #[test]
    fn sleep_grows_only_watered_crops_and_requires_home() {
        let mut s = farm();
        s.plots[0].crop = Some(Crop::Carrot);
        s.plots[0].watered = true;
        s.plots[1].crop = Some(Crop::Wheat);
        s.tick(
            0.,
            Controls {
                sleep: true,
                ..Default::default()
            },
        );
        assert_eq!(s.day, 1);
        s.u = 2.4;
        s.v = 4.8;
        s.tick(
            0.,
            Controls {
                sleep: true,
                ..Default::default()
            },
        );
        assert_eq!(s.day, 2);
        assert!(s.plots[0].ready());
        assert!(!s.plots[1].ready());
    }
    #[test]
    fn obstacles_and_map_edges_block_motion() {
        assert!(!walkable(2., 2.));
        assert!(!walkable(2., 8.));
        assert!(!walkable(12., 6.));
        assert!(walkable(5.5, 5.5));
        let mut s = farm();
        s.u = 4.8;
        s.v = 3.;
        for _ in 0..100 {
            s.tick(
                0.1,
                Controls {
                    x: -1.,
                    y: -8. / 18.,
                    ..Default::default()
                },
            );
        }
        assert!(walkable(s.u, s.v));
        assert!(s.u >= 4.6);
    }
    #[test]
    fn day_rolls_over_and_different_seeds_have_values() {
        let mut s = farm();
        s.clock = 119.99;
        s.tick(0.1, Controls::default());
        assert_eq!(s.day, 2);
        s.u = 7.5;
        s.v = 6.5;
        s.seed = Crop::Carrot;
        s.act();
        s.act();
        s.grow(24.);
        s.act();
        assert_eq!(s.coins, 25);
    }
}
