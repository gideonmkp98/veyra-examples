use std::f32::consts::FRAC_PI_3;
use veyra::{Camera3D, Vec3};

const RADIUS: f32 = 0.18;
const EYE_HEIGHT: f32 = 1.36;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Third,
    First,
    Overview,
}

impl View {
    pub fn next(self) -> Self {
        match self {
            Self::Third => Self::First,
            Self::First => Self::Overview,
            Self::Overview => Self::Third,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Third => "Third person",
            Self::First => "First person",
            Self::Overview => "Overzicht",
        }
    }
}

pub const COTTAGE: Vec3 = Vec3::new(-3.55, 0.07, -2.35);
pub const PINES: [Vec3; 3] = [
    Vec3::new(0.8, 0.07, -2.65),
    Vec3::new(4.7, 0.07, 2.9),
    Vec3::new(-4.65, 0.07, 2.25),
];
pub const PODIUM: Vec3 = Vec3::new(3.65, 0.16, 1.55);
pub const POND: Vec3 = Vec3::new(3.9, 0.025, -1.5);

struct Obstacle {
    center: Vec3,
    half_x: f32,
    half_z: f32,
    top: f32,
}

impl Obstacle {
    const fn new(center: Vec3, half_x: f32, half_z: f32, top: f32) -> Self {
        Self {
            center,
            half_x,
            half_z,
            top,
        }
    }

    fn contains(&self, point: Vec3, padding: f32) -> bool {
        point.y <= self.top + padding
            && (point.x - self.center.x).abs() < self.half_x + padding
            && (point.z - self.center.z).abs() < self.half_z + padding
    }
}

const OBSTACLES: [Obstacle; 7] = [
    Obstacle::new(COTTAGE, 1.38, 1.12, 2.54),
    Obstacle::new(PINES[0], 0.24, 0.24, 2.5),
    Obstacle::new(PINES[1], 0.24, 0.24, 2.5),
    Obstacle::new(PINES[2], 0.24, 0.24, 2.5),
    Obstacle::new(PODIUM, 0.70, 0.70, 0.32),
    Obstacle::new(POND, 0.85, 1.30, 0.12),
    Obstacle::new(Vec3::new(0.0, 0.0, -3.8), 4.84, 0.08, 0.74),
];

pub struct Walker {
    pub position: Vec3,
    pub yaw: f32,
    pitch: f32,
    pub view: View,
}

impl Walker {
    pub fn new() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, 3.65),
            yaw: 0.0,
            pitch: -0.22,
            view: View::Third,
        }
    }

    fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    pub fn look(&mut self, horizontal: f32, vertical: f32) {
        self.yaw = (self.yaw + horizontal).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + vertical).clamp(-1.25, 1.05);
    }

    pub fn walk(&mut self, forward: f32, side: f32, dt: f32) {
        let facing = self.forward();
        let right = Vec3::new(-facing.z, 0.0, facing.x);
        let direction = facing * forward + right * side;
        let delta = direction.normalized() * (2.65 * dt.clamp(0.0, 0.1));
        // Resolve one axis at a time so walking diagonally into a wall slides along it.
        for axis in [Vec3::new(delta.x, 0.0, 0.0), Vec3::new(0.0, 0.0, delta.z)] {
            let next = self.position + axis;
            if next.x.abs() <= 5.57
                && next.z.abs() <= 4.36
                && !OBSTACLES.iter().any(|solid| solid.contains(next, RADIUS))
            {
                self.position = next;
            }
        }
    }

    pub fn camera(&self) -> Camera3D {
        let direction = self.forward() * self.pitch.cos() + Vec3::UP * self.pitch.sin();
        let eye = self.position + Vec3::UP * EYE_HEIGHT;
        match self.view {
            View::First => Camera3D::perspective(eye, eye + direction, FRAC_PI_3),
            View::Third => {
                let desired = -direction * 3.05 + Vec3::UP * 0.45;
                let mut position = eye;
                // Sample the boom from the player outwards, stopping before world geometry.
                for step in 1..=32 {
                    let next = eye + desired * (step as f32 / 32.0);
                    if next.y < 0.25 || OBSTACLES.iter().any(|solid| solid.contains(next, 0.12)) {
                        break;
                    }
                    position = next;
                }
                Camera3D::perspective(position, eye + direction * 2.3, FRAC_PI_3)
            }
            View::Overview => Camera3D::orthographic(Vec3::new(-2.6, 11.0, 11.7), Vec3::ZERO, 10.2),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_stops_at_cottage_and_can_slide_along_it() {
        let mut walker = Walker::new();
        walker.position = Vec3::new(COTTAGE.x, 0.0, -0.9);
        for _ in 0..10 {
            walker.walk(1.0, 0.0, 0.1);
        }
        let near_wall = walker.position;
        assert!(near_wall.z > -1.06);
        walker.walk(1.0, 1.0, 0.1);
        assert!(walker.position.x > near_wall.x);
        assert_eq!(walker.position.z, near_wall.z);
    }

    #[test]
    fn camera_modes_use_eye_height_and_shorten_boom_near_wall() {
        let mut walker = Walker::new();
        walker.position = Vec3::new(COTTAGE.x, 0.0, -0.9);
        walker.yaw = std::f32::consts::PI;
        let camera = walker.camera();
        assert!(camera.position.z > -1.19);
        walker.view = walker.view.next();
        assert_eq!(
            walker.camera().position,
            walker.position + Vec3::UP * EYE_HEIGHT
        );
    }
}
