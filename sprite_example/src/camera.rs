use crate::world::{WORLD_H, WORLD_W};
use veyra::Vec2;
#[derive(Default)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
}
impl Camera {
    pub fn centered(x: f32, y: f32) -> Self {
        Self {
            x: (x - 240.).clamp(0., WORLD_W - 480.),
            y: (y - 192.).clamp(0., WORLD_H - 320.),
        }
    }
    pub fn follow(&mut self, x: f32, y: f32, dt: f32) {
        let target = Self::centered(x, y);
        let blend = 1. - (-10. * dt).exp();
        let pos = Vec2::new(self.x, self.y).lerp(Vec2::new(target.x, target.y), blend);
        self.x = pos.x;
        self.y = pos.y;
    }
    pub fn offset(&self, (w, h): (usize, usize)) -> (i32, i32) {
        let size = Vec2::new(w as f32, h as f32);
        let origin = Vec2::new(self.x, self.y) - (size - Vec2::new(480., 320.)) * 0.5;
        let pos = origin
            .clamp(Vec2::ZERO, Vec2::new(WORLD_W, WORLD_H) - size)
            .round();
        (pos.x as i32, pos.y as i32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stays_inside_map() {
        let c = Camera::centered(9999., 9999.);
        assert_eq!(c.x, WORLD_W - 480.);
        assert_eq!(c.y, WORLD_H - 320.);
        let c = Camera::centered(-5., -5.);
        assert_eq!(c.offset((480, 320)), (0, 0));
    }
}
