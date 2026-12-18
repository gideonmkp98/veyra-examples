use super::assets::Sprite;
/// Timing does not depend on rendering or the game engine.
pub struct Clip {
    frames: Vec<Sprite>,
    fps: f32,
}
impl Clip {
    pub fn new(frames: Vec<Sprite>, fps: f32) -> Result<Self, String> {
        if frames.is_empty() || !fps.is_finite() || fps <= 0. {
            return Err("Animation requires frames and a positive finite FPS".into());
        }
        Ok(Self { frames, fps })
    }
    pub fn sample(&self, seconds: f32) -> Sprite {
        self.frames[frame_index(seconds, self.fps, self.frames.len())]
    }
}
fn frame_index(seconds: f32, fps: f32, len: usize) -> usize {
    if !seconds.is_finite() || seconds < 0. {
        0
    } else {
        ((seconds * fps) as usize) % len
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loops_without_frame_rate_dependence() {
        assert_eq!(frame_index(0., 6., 6), 0);
        assert_eq!(frame_index(0.5, 6., 6), 3);
        assert_eq!(frame_index(1., 6., 6), 0);
        assert_eq!(frame_index(f32::NAN, 6., 6), 0);
    }
}
