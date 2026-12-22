use std::collections::VecDeque;
pub const NAMES: [&str; 4] = ["Wortel", "Bessen", "Mais", "Pompoen"];
pub const DAYS: [[u8; 4]; 6] = [
    [3, 2, 0, 0],
    [0, 3, 3, 0],
    [4, 0, 0, 4],
    [0, 4, 3, 3],
    [4, 4, 4, 0],
    [4, 4, 4, 4],
];
pub const PORTS: [&str; 6] = [
    "Duinbaai",
    "De Wadden",
    "Stormkaap",
    "Zilverstrand",
    "Noorderlicht",
    "Sterrenhaven",
];
pub const COST: [u32; 3] = [16, 24, 36];
pub fn point(i: usize) -> (i32, i32) {
    (
        136 + 20 * (i % 4) as i32 + 100 * (i / 16) as i32,
        90 + 20 * ((i / 4) % 4) as i32,
    )
}
pub fn field(x: i32, y: i32) -> Option<usize> {
    (0..32).find(|&i| {
        let (a, b) = point(i);
        (a - x).abs() < 10 && (b - y).abs() < 10
    })
}
#[derive(Clone, Copy)]
pub struct Plant {
    pub kind: usize,
    pub growth: f32,
    pub wet: bool,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Title,
    Options,
    Help,
    Restart,
    Quit,
    Play,
    Shop,
    Pause,
    Finish,
}
pub struct Farm {
    pub plots: [Option<Plant>; 32],
    pub seed: usize,
    pub day: usize,
    pub stock: [u8; 4],
    pub coins: u32,
    pub score: u32,
    pub perks: [bool; 3],
    pub mode: Mode,
    pub queue: VecDeque<(usize, usize)>,
    pub pos: (f32, f32),
    pub face: usize,
    pub action: usize,
    pub wait: f32,
    pub time: f32,
    pub elapsed: f32,
    pub voyage: f32,
    pub started: bool,
    pub streak: u32,
    pub last: f32,
    pub bursts: Vec<(usize, f32, u32)>,
    pub message: String,
    pub notice: f32,
}
impl Default for Farm {
    fn default() -> Self {
        let mut plots = [None; 32];
        for (i, kind, growth) in [
            (0, 0, 1.),
            (1, 0, 1.),
            (4, 0, 0.65),
            (5, 0, 0.4),
            (8, 3, 1.),
            (9, 3, 1.),
            (12, 3, 0.5),
            (16, 2, 1.),
            (17, 2, 1.),
            (18, 2, 0.7),
            (19, 2, 1.),
            (22, 1, 1.),
            (23, 1, 1.),
            (26, 1, 0.55),
            (27, 1, 0.7),
            (30, 1, 0.3),
        ] {
            plots[i] = Some(Plant {
                kind,
                growth,
                wet: false,
            });
        }
        Self {
            plots,
            seed: 0,
            day: 0,
            stock: [0; 4],
            coins: 0,
            score: 0,
            perks: [false; 3],
            mode: Mode::Play,
            queue: VecDeque::new(),
            pos: (216., 128.),
            face: 0,
            action: 0,
            wait: 0.,
            time: 0.,
            elapsed: 0.,
            voyage: 0.,
            started: false,
            streak: 0,
            last: -10.,
            bursts: vec![],
            message: String::new(),
            notice: 0.,
        }
    }
}
impl Farm {
    pub fn say(&mut self, s: String) {
        self.message = s;
        self.notice = 2.2;
    }
    pub fn buy(&mut self, i: usize) {
        if !self.perks[i] && self.coins >= COST[i] {
            self.coins -= COST[i];
            self.perks[i] = true;
        }
    }
    pub fn enqueue(&mut self, i: usize) {
        if !self.queue.iter().any(|q| q.0 == i) {
            self.started = true;
            self.queue.push_back((i, self.seed));
        }
    }
    fn work(&mut self, i: usize, seed: usize) {
        self.wait = 0.32;
        self.face = 3;
        let mut color = 0xffdb83;
        match self.plots[i] {
            None => {
                self.action = 2;
                self.plots[i] = Some(Plant {
                    kind: seed,
                    growth: 0.,
                    wet: self.perks[2],
                });
            }
            Some(p) if p.growth >= 1. => {
                self.action = 4;
                self.plots[i] = None;
                self.streak = if self.time - self.last < 2.5 {
                    (self.streak + 1).min(5)
                } else {
                    1
                };
                self.last = self.time;
                let gain = 1 + self.streak / 3;
                self.coins += gain;
                self.score += gain;
                self.stock[p.kind] = self.stock[p.kind].saturating_add(1);
                color = 0xfff394;
            }
            Some(mut p) => {
                self.action = 3;
                color = 0x70eaff;
                p.wet = true;
                p.growth = (p.growth + 0.20).min(1.);
                self.plots[i] = Some(p);
            }
        }
        self.bursts.push((i, 0., color));
    }
    pub fn rain(&self) -> bool {
        matches!(self.day, 1 | 4)
    }
    pub fn bonus(&self) -> u32 {
        (30. - self.elapsed).max(0.).ceil() as u32
    }
    fn ship(&mut self) {
        let order = DAYS[self.day];
        if self.voyage > 0. || !order.iter().zip(self.stock).all(|(&n, s)| s >= n) {
            return;
        }
        for (s, n) in self.stock.iter_mut().zip(order) {
            *s -= n;
        }
        let pay = 12 + self.bonus();
        let end = self.day + 1 == DAYS.len();
        self.say(format!("{} geleverd    +{} goud", PORTS[self.day], pay));
        self.coins += pay;
        self.score += pay;
        self.voyage = 3.;
        self.elapsed = 0.;
        if end {
            self.mode = Mode::Finish;
        } else {
            self.day += 1;
            if self.rain() {
                self.say(format!(
                    "+{pay} goud    ·    Regen geeft alle planten water"
                ));
            }
        }
    }
    pub fn tick(&mut self, dt: f32) {
        if self.mode != Mode::Play {
            return;
        }
        self.time += dt;
        self.notice -= dt;
        self.voyage = (self.voyage - dt).max(0.);
        for b in &mut self.bursts {
            b.1 += dt;
        }
        self.bursts.retain(|b| b.1 < 0.6);
        if !self.started {
            return;
        }
        if self.voyage == 0. {
            self.elapsed += dt;
        }
        let rain = self.rain();
        for p in self.plots.iter_mut().flatten() {
            if rain {
                p.wet = true;
            }
            let speed = if p.wet { 2. } else { 1. } * if self.perks[1] { 1.5 } else { 1. };
            p.growth = (p.growth + dt * speed / [7., 9., 12., 15.][p.kind]).min(1.);
        }
        self.wait -= dt;
        if self.wait <= 0. {
            self.action = 0;
            let next = self.queue.front().copied();
            let (x, y) = next.map_or((216, 118), |(i, _)| point(i));
            let (dx, dy) = (x as f32 - self.pos.0, (y + 10) as f32 - self.pos.1);
            let dist = dx.hypot(dy);
            let step = dt * if self.perks[0] { 180. } else { 105. };
            if dist <= step {
                self.pos = (x as f32, (y + 10) as f32);
                if let Some((i, seed)) = self.queue.pop_front() {
                    self.work(i, seed);
                } else {
                    self.face = 0;
                }
            } else {
                self.action = 1;
                self.face = if dx.abs() > dy.abs() {
                    if dx > 0. { 2 } else { 1 }
                } else if dy < 0. {
                    3
                } else {
                    0
                };
                self.pos.0 += dx * step / dist;
                self.pos.1 += dy * step / dist;
            }
        }
        self.ship();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queued_seeds_and_pause() {
        let mut f = Farm::default();
        f.enqueue(2);
        f.enqueue(2);
        f.seed = 3;
        f.enqueue(3);
        assert_eq!(f.queue.len(), 2);
        f.mode = Mode::Pause;
        f.tick(1.);
        assert_eq!(f.time, 0.);
        f.mode = Mode::Play;
        for _ in 0..50 {
            f.tick(0.05);
        }
        assert_eq!(f.plots[2].unwrap().kind, 0);
        assert_eq!(f.plots[3].unwrap().kind, 3);
    }
    #[test]
    fn upgrades_charge_once_and_rain_waters() {
        let mut f = Farm {
            coins: 40,
            ..Default::default()
        };
        f.buy(0);
        f.buy(0);
        f.buy(2);
        assert_eq!(f.coins, 24);
        assert_eq!(f.perks, [true, false, false]);
        f.day = 1;
        f.started = true;
        f.tick(0.05);
        assert!(f.plots.iter().flatten().all(|p| p.wet));
    }
    #[test]
    fn complete_all_routes_through_field_actions() {
        let mut f = Farm::default();
        for (day, order) in DAYS.iter().enumerate() {
            assert_eq!(f.day, day);
            for (kind, &n) in order.iter().enumerate() {
                for _ in 0..n {
                    let i = f
                        .plots
                        .iter()
                        .position(|p| p.is_some_and(|p| p.kind == kind))
                        .unwrap_or_else(|| f.plots.iter().position(Option::is_none).unwrap());
                    if f.plots[i].is_none() {
                        f.seed = kind;
                        f.enqueue(i);
                    }
                    for _ in 0..180 {
                        f.tick(0.1);
                    }
                    f.enqueue(i);
                    for _ in 0..25 {
                        f.tick(0.1);
                    }
                }
            }
        }
        assert_eq!(f.mode, Mode::Finish);
        assert_eq!(f.stock, [0; 4]);
    }
}
