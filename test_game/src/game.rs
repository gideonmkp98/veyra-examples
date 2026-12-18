use crate::scene;
use std::collections::VecDeque;
use veyra::{Canvas, Game, Input, Key};

pub const LEFT: f32 = 34.;
pub const RIGHT: f32 = 666.;
pub const TOP: f32 = 190.;
pub const BOTTOM: f32 = 560.;
pub const PADDLE_Y: f32 = 512.;
pub const PADDLE_W: f32 = 126.;
pub const RADIUS: f32 = 5.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    Playing,
    Paused,
    Won,
    Lost,
}
#[derive(Clone, Copy)]
pub struct Brick {
    pub x: f32,
    pub y: f32,
    pub row: usize,
    pub alive: bool,
}
pub struct Particle {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    pub life: f32,
    pub row: usize,
}
#[derive(Default)]
struct Controls {
    axis: f32,
    launch: bool,
    pause: bool,
    restart: bool,
}
pub struct State {
    pub paddle: f32,
    pub ball: (f32, f32),
    velocity: (f32, f32),
    pub bricks: Vec<Brick>,
    pub phase: Phase,
    pub score: u32,
    pub best: u32,
    pub lives: u32,
    pub chain: u32,
    pub trail: VecDeque<(f32, f32)>,
    pub particles: Vec<Particle>,
}
impl State {
    pub fn new() -> Self {
        let mut state = Self {
            paddle: 350.,
            ball: (350., 501.),
            velocity: (0., 0.),
            bricks: (0..5)
                .flat_map(|row| {
                    (0..9).map(move |col| Brick {
                        x: 56. + col as f32 * 66.,
                        y: 216. + row as f32 * 31.,
                        row,
                        alive: true,
                    })
                })
                .collect(),
            phase: Phase::Ready,
            score: 0,
            best: 0,
            lives: 3,
            chain: 0,
            trail: VecDeque::new(),
            particles: Vec::new(),
        };
        state.dock();
        state
    }
    fn dock(&mut self) {
        self.ball = (self.paddle, PADDLE_Y - RADIUS - 1.);
        self.velocity = (0., 0.);
        self.trail.clear();
        self.chain = 0;
    }
    fn tick(&mut self, dt: f32, controls: Controls) {
        if controls.restart || (controls.launch && matches!(self.phase, Phase::Won | Phase::Lost)) {
            let best = self.best;
            *self = Self::new();
            self.best = best;
            return;
        }
        if controls.pause {
            self.phase = match self.phase {
                Phase::Playing => Phase::Paused,
                Phase::Paused => Phase::Playing,
                other => other,
            };
            return;
        }
        if matches!(self.phase, Phase::Paused | Phase::Won | Phase::Lost) {
            return;
        }
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        if self.phase == Phase::Ready && controls.launch {
            self.phase = Phase::Playing;
            self.velocity = (140., -280.);
        }
        let steps = (dt / (1. / 240.)).ceil().max(1.) as usize;
        let step = dt / steps as f32;
        for _ in 0..steps {
            self.paddle = (self.paddle + controls.axis * 560. * step)
                .clamp(LEFT + PADDLE_W / 2., RIGHT - PADDLE_W / 2.);
            for p in &mut self.particles {
                p.life -= step;
                p.x += p.vx * step;
                p.y += p.vy * step;
                p.vy += 180. * step;
            }
            self.particles.retain(|p| p.life > 0.);
            if self.phase == Phase::Ready {
                self.dock();
                continue;
            }
            if self.phase != Phase::Playing {
                break;
            }
            self.physics(step);
        }
    }
    fn physics(&mut self, dt: f32) {
        let previous = self.ball;
        self.ball.0 += self.velocity.0 * dt;
        self.ball.1 += self.velocity.1 * dt;
        if self.ball.0 - RADIUS < LEFT {
            self.ball.0 = LEFT + RADIUS;
            self.velocity.0 = self.velocity.0.abs();
        }
        if self.ball.0 + RADIUS > RIGHT {
            self.ball.0 = RIGHT - RADIUS;
            self.velocity.0 = -self.velocity.0.abs();
        }
        if self.ball.1 - RADIUS < TOP {
            self.ball.1 = TOP + RADIUS;
            self.velocity.1 = self.velocity.1.abs();
        }
        if self.velocity.1 > 0.
            && previous.1 + RADIUS <= PADDLE_Y
            && self.ball.1 + RADIUS >= PADDLE_Y
            && (self.ball.0 - self.paddle).abs() < PADDLE_W / 2. + RADIUS
        {
            self.ball.1 = PADDLE_Y - RADIUS;
            let offset = ((self.ball.0 - self.paddle) / (PADDLE_W / 2.)).clamp(-1., 1.);
            let speed = self.velocity.0.hypot(self.velocity.1).max(315.);
            let angle = offset * 1.05;
            self.velocity = (speed * angle.sin(), -speed * angle.cos());
            // Avoid an endless vertical loop on a perfectly centered bounce.
            if self.velocity.0.abs() < 35. {
                self.velocity.0 = if self.velocity.0 < 0. { -35. } else { 35. };
            }
            self.chain = 0;
        }
        for index in 0..self.bricks.len() {
            let b = self.bricks[index];
            if !b.alive {
                continue;
            }
            let overlap_x = (self.ball.0 + RADIUS - b.x).min(b.x + 58. - (self.ball.0 - RADIUS));
            let overlap_y = (self.ball.1 + RADIUS - b.y).min(b.y + 21. - (self.ball.1 - RADIUS));
            if overlap_x <= 0. || overlap_y <= 0. {
                continue;
            }
            if overlap_x < overlap_y {
                if self.ball.0 < b.x + 29. {
                    self.ball.0 = b.x - RADIUS;
                    self.velocity.0 = -self.velocity.0.abs();
                } else {
                    self.ball.0 = b.x + 58. + RADIUS;
                    self.velocity.0 = self.velocity.0.abs();
                }
            } else if self.ball.1 < b.y + 10.5 {
                self.ball.1 = b.y - RADIUS;
                self.velocity.1 = -self.velocity.1.abs();
            } else {
                self.ball.1 = b.y + 21. + RADIUS;
                self.velocity.1 = self.velocity.1.abs();
            }
            self.bricks[index].alive = false;
            self.chain += 1;
            self.score += 100 * self.chain.min(5);
            self.best = self.best.max(self.score);
            let speed = self.velocity.0.hypot(self.velocity.1);
            let factor = (speed + 4.).min(520.) / speed.max(1.);
            self.velocity.0 *= factor;
            self.velocity.1 *= factor;
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.;
                self.particles.push(Particle {
                    x: b.x + 29.,
                    y: b.y + 10.,
                    vx: a.cos() * 90.,
                    vy: a.sin() * 65. - 40.,
                    life: 0.55,
                    row: b.row,
                });
            }
            if self.bricks.iter().all(|b| !b.alive) {
                self.phase = Phase::Won;
            }
            break;
        }
        if self.ball.1 - RADIUS > BOTTOM {
            self.lives -= 1;
            self.phase = if self.lives == 0 {
                Phase::Lost
            } else {
                Phase::Ready
            };
            self.dock();
            return;
        }
        self.trail.push_back(self.ball);
        if self.trail.len() > 18 {
            self.trail.pop_front();
        }
    }
}

pub struct PrismBreak {
    state: State,
    frame: Canvas,
}
impl PrismBreak {
    pub fn new() -> Self {
        Self {
            state: State::new(),
            frame: Canvas::new(960, 640),
        }
    }
}
impl Game for PrismBreak {
    fn update(&mut self, dt: f32, input: &Input) {
        let left = input.is_key_down(Key::A) || input.is_key_down(Key::Left);
        let right = input.is_key_down(Key::D) || input.is_key_down(Key::Right);
        self.state.tick(
            dt,
            Controls {
                axis: right as i32 as f32 - left as i32 as f32,
                launch: input.is_key_just_pressed(Key::Space)
                    || input.is_key_just_pressed(Key::Enter),
                pause: input.is_key_just_pressed(Key::P),
                restart: input.is_key_just_pressed(Key::R),
            },
        );
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        scene::draw(&mut self.frame, &self.state);
        scene::present(&self.frame, canvas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn playing() -> State {
        let mut s = State::new();
        s.phase = Phase::Playing;
        s
    }
    #[test]
    fn launch_move_pause_and_restart() {
        let mut s = State::new();
        s.tick(
            0.1,
            Controls {
                axis: 1.,
                ..Default::default()
            },
        );
        assert!((s.paddle - 406.).abs() < 0.001);
        assert_eq!(s.ball.0, s.paddle);
        s.tick(
            0.016,
            Controls {
                launch: true,
                ..Default::default()
            },
        );
        assert_eq!(s.phase, Phase::Playing);
        s.tick(
            0.,
            Controls {
                pause: true,
                ..Default::default()
            },
        );
        let ball = s.ball;
        s.tick(
            0.1,
            Controls {
                axis: 1.,
                ..Default::default()
            },
        );
        assert_eq!(s.ball, ball);
        s.score = 400;
        s.best = 400;
        s.tick(
            0.,
            Controls {
                restart: true,
                ..Default::default()
            },
        );
        assert_eq!(s.phase, Phase::Ready);
        assert_eq!(s.score, 0);
        assert_eq!(s.best, 400);
    }
    #[test]
    fn walls_and_paddle_bounce_inward() {
        let mut s = playing();
        s.ball = (LEFT + 5., 450.);
        s.velocity = (-300., 0.);
        s.physics(1. / 240.);
        assert!(s.velocity.0 > 0.);
        s.ball = (s.paddle + 35., PADDLE_Y - 6.);
        s.velocity = (0., 300.);
        s.physics(0.01);
        assert!(s.velocity.1 < 0. && s.velocity.0 > 0.);
    }
    #[test]
    fn brick_hit_scores_once_and_last_brick_wins() {
        let mut s = playing();
        for b in &mut s.bricks {
            b.alive = false;
        }
        s.bricks[0].alive = true;
        s.ball = (80., 244.);
        s.velocity = (0., -300.);
        s.physics(0.01);
        assert!(!s.bricks[0].alive);
        assert_eq!(s.score, 100);
        assert_eq!(s.phase, Phase::Won);
        assert!(s.velocity.1 > 0.);
    }
    #[test]
    fn miss_costs_one_life_and_game_over_can_restart() {
        let mut s = playing();
        s.ball = (40., 570.);
        s.velocity = (0., 300.);
        s.tick(0.1, Controls::default());
        assert_eq!(s.lives, 2);
        assert_eq!(s.phase, Phase::Ready);
        s.phase = Phase::Playing;
        s.lives = 1;
        s.ball = (40., 570.);
        s.tick(0.1, Controls::default());
        assert_eq!(s.phase, Phase::Lost);
        assert_eq!(s.lives, 0);
        s.tick(
            0.,
            Controls {
                launch: true,
                ..Default::default()
            },
        );
        assert_eq!(s.lives, 3);
    }
    #[test]
    fn long_frame_cannot_tunnel_through_brick() {
        let mut s = playing();
        s.ball = (80., 270.);
        s.velocity = (0., -520.);
        s.tick(0.1, Controls::default());
        assert!(s.score > 0);
        assert!(s.velocity.1 > 0.);
    }
    #[test]
    fn movement_is_consistent_across_frame_rates() {
        let mut a = playing();
        a.ball = (350., 450.);
        a.velocity = (50., -50.);
        let mut b = playing();
        b.ball = a.ball;
        b.velocity = a.velocity;
        for _ in 0..30 {
            a.tick(1. / 30., Controls::default());
        }
        for _ in 0..120 {
            b.tick(1. / 120., Controls::default());
        }
        assert!((a.ball.0 - b.ball.0).abs() < 0.05 && (a.ball.1 - b.ball.1).abs() < 0.05);
    }
    #[test]
    fn paddle_stays_inside_arena() {
        let mut s = State::new();
        for _ in 0..100 {
            s.tick(
                0.1,
                Controls {
                    axis: -1.,
                    ..Default::default()
                },
            );
        }
        assert_eq!(s.paddle, LEFT + PADDLE_W / 2.);
    }
}
