use veyra::{Rect, Vec2 as V, move_and_slide};

pub const HOME: V = V::new(272., 208.);
pub const DOORS: [V; 4] = [
    V::new(80., 144.),
    V::new(464., 144.),
    V::new(80., 304.),
    V::new(464., 304.),
];
pub const NAMES: [&str; 4] = ["Torenhuis", "Molen", "Boshut", "Bakker"];
pub const LIMIT: f32 = 60.;
pub const TOTAL: usize = 8;
pub const COOLDOWN: f32 = 1.35;
pub const BOUNDS: Rect = Rect::new(30., 119., 484., 199.);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    Ready,
    Running,
    Paused,
    Won,
    Lost,
}

pub struct Round {
    pub phase: Phase,
    pub time: f32,
    pub remaining: f32,
    pub position: V,
    pub facing: usize,
    pub moving: bool,
    pub carrying: bool,
    pub delivered: usize,
    pub route: [usize; TOTAL],
    pub cooldown: f32,
    pub dash: f32,
    direction: V,
    pub grace: f32,
    pub notice: f32,
    pub message: &'static str,
    pub hits: u32,
}

impl Round {
    pub fn new(seed: u32) -> Self {
        let mut route = [0, 1, 2, 3, 0, 1, 2, 3];
        let mut r = seed;
        for half in route.chunks_mut(4) {
            for i in (1..4).rev() {
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                half.swap(i, (r >> 16) as usize % (i + 1));
            }
        }
        if route[4] == route[3] {
            route.swap(4, 5);
        }
        Self {
            phase: Phase::Ready,
            time: 0.,
            remaining: LIMIT,
            position: HOME + V::new(0., 38.),
            facing: 4,
            moving: false,
            carrying: false,
            delivered: 0,
            route,
            cooldown: 0.,
            dash: 0.,
            direction: V::UP,
            grace: 0.,
            notice: 0.,
            message: "",
            hits: 0,
        }
    }
    pub fn target(&self) -> Option<usize> {
        self.route
            .get(self.delivered)
            .copied()
            .filter(|_| self.carrying)
    }
    pub fn goal(&self) -> V {
        self.target().map_or(HOME, |i| DOORS[i])
    }
    pub fn enemies(&self) -> [V; 3] {
        let t = self.time;
        [
            V::new(176., 223. + (t * 1.52).sin() * 78.),
            V::new(368., 223. + (t * 1.73 + 1.5).sin() * 78.),
            V::new(272. + (t * 1.9).sin() * 103., 282.),
        ]
    }
    pub fn count(&self) -> usize {
        if self.delivered >= 4 { 3 } else { 2 }
    }
    fn notify(&mut self, text: &'static str) {
        self.message = text;
        self.notice = 0.82;
    }
    pub fn step(&mut self, dt: f32, input: V, boost: bool, blocks: &[Rect]) {
        if self.phase != Phase::Running {
            return;
        }
        // Kleine stappen houden snelle beweging en contact met doelen betrouwbaar.
        let n = (dt * 120.).ceil().max(1.) as usize;
        for i in 0..n {
            self.tick(dt / n as f32, input, boost && i == 0, blocks);
            if self.phase != Phase::Running {
                break;
            }
        }
    }
    fn tick(&mut self, dt: f32, input: V, boost: bool, blocks: &[Rect]) {
        self.time += dt;
        for t in [
            &mut self.remaining,
            &mut self.cooldown,
            &mut self.grace,
            &mut self.dash,
            &mut self.notice,
        ] {
            *t = (*t - dt).max(0.);
        }
        if self.remaining <= 0. {
            self.phase = Phase::Lost;
            return;
        }
        if self.dash == 0. && input != V::ZERO {
            self.direction = input.normalized();
            self.facing = ((input.x.atan2(input.y) / std::f32::consts::FRAC_PI_4).round() as i32)
                .rem_euclid(8) as usize;
        }
        if boost && self.cooldown == 0. {
            self.dash = 0.19;
            self.cooldown = COOLDOWN;
        }
        self.moving = input != V::ZERO || self.dash > 0.;
        if self.moving {
            let velocity = self.direction * if self.dash > 0. { 340. } else { 104. };
            let rect = Rect::centered(self.position, V::new(12., 8.));
            self.position = move_and_slide(rect, velocity * dt, blocks, Some(BOUNDS)).center();
        }
        if self.dash == 0.
            && self.grace == 0.
            && self.enemies()[..self.count()]
                .iter()
                .any(|e| e.distance_to(self.position) < 17.)
        {
            self.hits += 1;
            self.grace = 1.25;
            self.remaining = (self.remaining - 3.).max(0.);
            self.notify("SLIJM!  -3 SEC");
            if self.remaining == 0. {
                self.phase = Phase::Lost;
                return;
            }
        }
        if self.position.distance_to(self.goal()) <= 23. {
            if self.carrying {
                self.delivered += 1;
                self.carrying = false;
                self.notify(if self.delivered == 4 {
                    "EXTRA SLIJM!"
                } else {
                    "BEZORGD!"
                });
                if self.delivered == TOTAL {
                    self.phase = Phase::Won;
                }
            } else {
                self.carrying = true;
                self.notify("PAKJE MEE!");
            }
        }
    }
}
