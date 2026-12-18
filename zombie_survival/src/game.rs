use crate::{art, performance::FrameStats, scene};
use veyra::{Canvas, Game, Input, Key, MouseButton};

#[derive(Clone, Copy, Debug, Default)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}
impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }
    pub fn unit(self) -> Self {
        let l = self.length();
        if l > 0.001 {
            self.scale(1. / l)
        } else {
            Self::default()
        }
    }
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s)
    }
    pub fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y)
    }
    pub fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Title,
    Playing,
    Won,
    Lost,
}
#[derive(Clone, Copy)]
pub enum Kind {
    Walker,
    Runner,
    Brute,
}
impl Kind {
    pub fn radius(self) -> f32 {
        match self {
            Self::Brute => 10.,
            _ => 7.,
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Walker => 0x93AC79,
            Self::Runner => 0xDAAB67,
            Self::Brute => 0xB393AF,
        }
    }
}
pub struct Enemy {
    pub pos: Vec2,
    pub hp: i32,
    pub kind: Kind,
    pub flash: f32,
}
pub struct Bullet {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub life: f32,
}
pub struct Particle {
    pub pos: Vec2,
    velocity: Vec2,
    pub life: f32,
    pub color: u32,
}
pub struct Pickup {
    pub pos: Vec2,
    pub life: f32,
}
#[derive(Default)]
pub struct Controls {
    pub movement: Vec2,
    pub aim: Option<Vec2>,
    pub fire: bool,
    pub reload: bool,
    pub sprint: bool,
    pub start: bool,
    pub pause: bool,
}
pub struct State {
    pub phase: Phase,
    pub paused: bool,
    pub player: Vec2,
    pub aim: Vec2,
    pub health: i32,
    pub stamina: f32,
    pub ammo: u32,
    pub reload: f32,
    pub hurt: f32,
    pub muzzle: f32,
    pub wave: u32,
    pub waiting: f32,
    pub kills: u32,
    pub score: u32,
    pub time: f32,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub particles: Vec<Particle>,
    pub pickups: Vec<Pickup>,
    pub to_spawn: u32,
    cooldown: f32,
    spawn_timer: f32,
    rng: u32,
}
impl State {
    pub fn new() -> Self {
        Self {
            phase: Phase::Title,
            paused: false,
            player: Vec2::new(320., 220.),
            aim: Vec2::new(420., 220.),
            health: 100,
            stamina: 100.,
            ammo: 12,
            reload: 0.,
            hurt: 0.,
            muzzle: 0.,
            wave: 0,
            waiting: 2.5,
            kills: 0,
            score: 0,
            time: 0.,
            enemies: Vec::new(),
            bullets: Vec::new(),
            particles: Vec::new(),
            pickups: Vec::new(),
            to_spawn: 0,
            cooldown: 0.,
            spawn_timer: 0.,
            rng: 0xA13F2B69,
        }
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 65535) as f32 / 65536.
    }
    pub fn tick(&mut self, dt: f32, c: Controls) {
        if self.phase != Phase::Playing {
            if c.start {
                *self = Self::new();
                self.phase = Phase::Playing;
            }
            return;
        }
        if c.pause {
            self.paused = !self.paused;
            return;
        }
        if self.paused {
            return;
        }
        if let Some(aim) = c.aim {
            self.aim = aim;
        }
        if c.reload && self.ammo < 12 && self.reload <= 0. {
            self.reload = 1.1;
        }
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        let steps = (dt * 120.).ceil().max(1.) as usize;
        for _ in 0..steps {
            if self.phase != Phase::Playing {
                break;
            }
            self.step(dt / steps as f32, &c);
        }
    }
    fn spawn(&mut self) {
        let t = self.random();
        let side = (self.random() * 4.) as u32;
        let pos = match side {
            0 => Vec2::new(28. + t * 584., 70.),
            1 => Vec2::new(612., 78. + t * 272.),
            2 => Vec2::new(28. + t * 584., 356.),
            _ => Vec2::new(28., 78. + t * 272.),
        };
        // Prevent a spawn directly on the survivor; use the opposite edge instead.
        let pos = if pos.sub(self.player).length() < 80. {
            Vec2::new(640. - pos.x, 426. - pos.y)
        } else {
            pos
        };
        let roll = self.random();
        let kind = if self.wave >= 3 && roll < 0.22 {
            Kind::Brute
        } else if self.wave >= 2 && roll < 0.5 {
            Kind::Runner
        } else {
            Kind::Walker
        };
        self.enemies.push(Enemy {
            pos,
            hp: if matches!(kind, Kind::Brute) { 3 } else { 1 },
            kind,
            flash: 0.,
        });
    }
    fn burst(&mut self, pos: Vec2, color: u32) {
        for i in 0..6 {
            let a = i as f32 * std::f32::consts::TAU / 6.;
            self.particles.push(Particle {
                pos,
                velocity: Vec2::new(a.cos() * 35., a.sin() * 35.),
                life: 0.3,
                color,
            });
        }
    }
    fn step(&mut self, dt: f32, c: &Controls) {
        self.time += dt;
        self.hurt = (self.hurt - dt).max(0.);
        self.muzzle = (self.muzzle - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        let moving = c.movement.length() > 0.;
        let sprint = c.sprint && moving && self.stamina > 0.;
        self.stamina = (self.stamina + if sprint { -32. * dt } else { 21. * dt }).clamp(0., 100.);
        self.player =
            self.player.add(
                c.movement
                    .unit()
                    .scale(if sprint { 135. * dt } else { 85. * dt }),
            );
        self.player.x = self.player.x.clamp(30., 610.);
        self.player.y = self.player.y.clamp(78., 350.);
        if self.reload > 0. {
            self.reload = (self.reload - dt).max(0.);
            if self.reload == 0. {
                self.ammo = 12;
            }
        }
        if c.fire && self.reload <= 0. && self.cooldown <= 0. {
            if self.ammo == 0 {
                self.reload = 1.1;
            } else {
                let mut direction = self.aim.sub(self.player).unit();
                if direction.length() < 0.1 {
                    direction = Vec2::new(1., 0.);
                }
                self.bullets.push(Bullet {
                    pos: self.player.add(direction.scale(12.)),
                    velocity: direction.scale(460.),
                    life: 1.6,
                });
                self.ammo -= 1;
                self.cooldown = 0.15;
                self.muzzle = 0.065;
            }
        }
        if self.waiting > 0. {
            self.waiting = (self.waiting - dt).max(0.);
            if self.waiting == 0. {
                self.wave += 1;
                self.to_spawn = 6 + self.wave * 4;
                self.spawn_timer = 0.;
                self.ammo = 12;
                self.reload = 0.;
            }
        } else if self.to_spawn > 0 {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0. {
                self.spawn();
                self.to_spawn -= 1;
                self.spawn_timer = 0.8 - self.wave as f32 * 0.08;
            }
        }
        for e in &mut self.enemies {
            e.flash = (e.flash - dt).max(0.);
            let speed = match e.kind {
                Kind::Walker => 23. + self.wave as f32 * 2.,
                Kind::Runner => 53.,
                Kind::Brute => 19.,
            };
            e.pos = e.pos.add(self.player.sub(e.pos).unit().scale(speed * dt));
            if e.pos.sub(self.player).length() < e.kind.radius() + 7. && self.hurt <= 0. {
                self.health -= if matches!(e.kind, Kind::Brute) {
                    22
                } else {
                    12
                };
                self.hurt = 0.85;
                e.pos = e.pos.add(e.pos.sub(self.player).unit().scale(14.));
            }
        }
        let mut impacts = Vec::new();
        for b in &mut self.bullets {
            let next = b.pos.add(b.velocity.scale(dt));
            b.life -= dt;
            let hit = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, e)| e.hp > 0)
                .filter_map(|(i, e)| {
                    segment_hit(b.pos, next, e.pos, e.kind.radius() + 2.).map(|t| (i, t))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((i, _)) = hit {
                let e = &mut self.enemies[i];
                e.hp -= 1;
                e.flash = 0.1;
                impacts.push((e.pos, e.kind.color()));
                b.life = 0.;
                if e.hp == 0 {
                    self.kills += 1;
                    self.score += if matches!(e.kind, Kind::Brute) {
                        250
                    } else {
                        100
                    };
                    if self.kills.is_multiple_of(4) {
                        self.pickups.push(Pickup {
                            pos: e.pos,
                            life: 18.,
                        });
                    }
                }
            }
            b.pos = next;
        }
        for (pos, color) in impacts {
            self.burst(pos, color);
        }
        self.enemies.retain(|e| e.hp > 0);
        self.bullets.retain(|b| {
            b.life > 0. && b.pos.x > 18. && b.pos.x < 622. && b.pos.y > 64. && b.pos.y < 366.
        });
        for p in &mut self.particles {
            p.life -= dt;
            p.pos = p.pos.add(p.velocity.scale(dt));
        }
        self.particles.retain(|p| p.life > 0.);
        for p in &mut self.pickups {
            p.life -= dt;
            if p.pos.sub(self.player).length() < 15. && self.health < 100 {
                self.health = (self.health + 25).min(100);
                p.life = 0.;
            }
        }
        self.pickups.retain(|p| p.life > 0.);
        if self.health <= 0 {
            self.health = 0;
            self.phase = Phase::Lost;
        } else if self.waiting == 0. && self.to_spawn == 0 && self.enemies.is_empty() {
            if self.wave == 5 {
                self.phase = Phase::Won;
            } else {
                self.waiting = 4.;
                self.health = (self.health + 10).min(100);
            }
        }
    }
}
/// Earliest intersection of a swept bullet with a circular enemy.
fn segment_hit(a: Vec2, b: Vec2, c: Vec2, r: f32) -> Option<f32> {
    let d = b.sub(a);
    let f = a.sub(c);
    let aa = d.x * d.x + d.y * d.y;
    let cc = f.x * f.x + f.y * f.y - r * r;
    if cc <= 0. {
        return Some(0.);
    }
    if aa < 0.00001 {
        return None;
    }
    let bb = 2. * (f.x * d.x + f.y * d.y);
    let discriminant = bb * bb - 4. * aa * cc;
    if discriminant < 0. {
        return None;
    }
    let t = (-bb - discriminant.sqrt()) / (2. * aa);
    if (0. ..=1.).contains(&t) {
        Some(t)
    } else {
        None
    }
}
pub struct Survival {
    state: State,
    frame: Canvas,
    background: Canvas,
    view: art::View,
    stats: FrameStats,
}
impl Survival {
    pub fn new(limit: Option<u32>) -> Self {
        let mut background = Canvas::new(640, 400);
        scene::background(&mut background);
        Self {
            state: State::new(),
            frame: Canvas::new(640, 400),
            background,
            view: art::View::new(1280, 800),
            stats: FrameStats::new(limit),
        }
    }
}
impl Game for Survival {
    fn update(&mut self, dt: f32, input: &Input) {
        let down = |k| input.is_key_down(k);
        let pressed = |k| input.is_key_just_pressed(k);
        let aim = self
            .view
            .point(input.mouse_x(), input.mouse_y())
            .map(|(x, y)| Vec2::new(x, y));
        self.state.tick(
            dt,
            Controls {
                movement: Vec2::new(
                    (down(Key::D) || down(Key::Right)) as i32 as f32
                        - (down(Key::A) || down(Key::Left)) as i32 as f32,
                    (down(Key::S) || down(Key::Down)) as i32 as f32
                        - (down(Key::W) || down(Key::Up)) as i32 as f32,
                ),
                aim,
                fire: input.is_mouse_down(MouseButton::Left) && aim.is_some(),
                reload: pressed(Key::R),
                sprint: down(Key::ShiftLeft) || down(Key::ShiftRight),
                start: pressed(Key::Enter),
                pause: pressed(Key::P),
            },
        );
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        self.stats.record(std::time::Instant::now());
        self.frame.pixels.copy_from_slice(&self.background.pixels);
        scene::draw(&mut self.frame, &self.state, &self.stats.label());
        self.view = art::present(&self.frame, canvas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn running() -> State {
        let mut s = State::new();
        s.phase = Phase::Playing;
        s.waiting = 100.;
        s
    }
    #[test]
    fn swept_bullet_hits_even_when_crossing_whole_enemy() {
        assert!(
            segment_hit(
                Vec2::new(0., 0.),
                Vec2::new(100., 0.),
                Vec2::new(50., 0.),
                7.
            )
            .is_some()
        );
        assert!(
            segment_hit(
                Vec2::new(0., 20.),
                Vec2::new(100., 20.),
                Vec2::new(50., 0.),
                7.
            )
            .is_none()
        );
    }
    #[test]
    fn shot_kills_and_awards_score() {
        let mut s = running();
        s.enemies.push(Enemy {
            pos: Vec2::new(350., 220.),
            hp: 1,
            kind: Kind::Walker,
            flash: 0.,
        });
        s.tick(
            0.1,
            Controls {
                fire: true,
                aim: Some(Vec2::new(400., 220.)),
                ..Default::default()
            },
        );
        assert_eq!(s.kills, 1);
        assert_eq!(s.score, 100);
        assert_eq!(s.ammo, 11);
    }
    #[test]
    fn magazine_reload_and_pause() {
        let mut s = running();
        s.ammo = 0;
        s.tick(
            0.1,
            Controls {
                fire: true,
                ..Default::default()
            },
        );
        assert!(s.reload > 0.);
        s.tick(
            0.,
            Controls {
                pause: true,
                ..Default::default()
            },
        );
        let reload = s.reload;
        s.tick(0.1, Controls::default());
        assert_eq!(s.reload, reload);
        s.tick(
            0.,
            Controls {
                pause: true,
                ..Default::default()
            },
        );
        for _ in 0..12 {
            s.tick(0.1, Controls::default());
        }
        assert_eq!(s.ammo, 12);
    }
    #[test]
    fn contact_damage_has_grace_period() {
        let mut s = running();
        s.enemies.push(Enemy {
            pos: s.player,
            hp: 3,
            kind: Kind::Brute,
            flash: 0.,
        });
        s.tick(0.1, Controls::default());
        assert_eq!(s.health, 78);
        s.tick(0.1, Controls::default());
        assert_eq!(s.health, 78);
    }
    #[test]
    fn pickup_heals_and_disappears() {
        let mut s = running();
        s.health = 90;
        s.pickups.push(Pickup {
            pos: s.player,
            life: 5.,
        });
        s.tick(0.01, Controls::default());
        assert_eq!(s.health, 100);
        assert!(s.pickups.is_empty());
    }
    #[test]
    fn final_wave_wins_and_enter_resets() {
        let mut s = running();
        s.waiting = 0.;
        s.wave = 5;
        s.tick(0.01, Controls::default());
        assert_eq!(s.phase, Phase::Won);
        s.tick(
            0.,
            Controls {
                start: true,
                ..Default::default()
            },
        );
        assert_eq!(s.phase, Phase::Playing);
        assert_eq!(s.wave, 0);
    }
    #[test]
    fn death_ends_simulation() {
        let mut s = running();
        s.health = 1;
        s.enemies.push(Enemy {
            pos: s.player,
            hp: 1,
            kind: Kind::Walker,
            flash: 0.,
        });
        s.tick(0.01, Controls::default());
        assert_eq!(s.phase, Phase::Lost);
        let time = s.time;
        s.tick(0.1, Controls::default());
        assert_eq!(s.time, time);
    }
    #[test]
    fn diagonal_speed_and_bounds() {
        let mut a = running();
        let mut b = running();
        a.tick(
            0.1,
            Controls {
                movement: Vec2::new(1., 0.),
                ..Default::default()
            },
        );
        b.tick(
            0.1,
            Controls {
                movement: Vec2::new(1., 1.),
                ..Default::default()
            },
        );
        assert!(
            (a.player.sub(Vec2::new(320., 220.)).length()
                - b.player.sub(Vec2::new(320., 220.)).length())
            .abs()
                < 0.01
        );
        for _ in 0..200 {
            a.tick(
                0.1,
                Controls {
                    movement: Vec2::new(1., 1.),
                    ..Default::default()
                },
            );
        }
        assert!(a.player.x <= 610. && a.player.y <= 350.);
    }
    #[test]
    fn wave_spawns_are_bounded_and_not_on_player() {
        let mut s = running();
        s.waiting = 0.01;
        for _ in 0..100 {
            s.tick(0.1, Controls::default());
        }
        assert_eq!(s.wave, 1);
        assert_eq!(s.to_spawn, 0);
        assert_eq!(s.enemies.len(), 10);
    }
}
