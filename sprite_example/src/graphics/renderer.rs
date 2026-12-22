use veyra::{Canvas, Color, PixelViewport};
pub const WIDTH: usize = 480;
pub const HEIGHT: usize = 320;
/// Keep at least the original play area. Use extra space to reveal more map.
pub fn viewport(w: usize, h: usize) -> (usize, usize) {
    let fit = (w as f64 / WIDTH as f64).min(h as f64 / HEIGHT as f64);
    let scale = if fit >= 2. { fit.floor() } else { fit };
    let max_w = crate::world::WORLD_W as usize;
    let max_h = crate::world::WORLD_H as usize;
    let scale = scale
        .max(w as f64 / max_w as f64)
        .max(h as f64 / max_h as f64);
    (
        ((w as f64 / scale).round() as usize).clamp(WIDTH, max_w),
        ((h as f64 / scale).round() as usize).clamp(HEIGHT, max_h),
    )
}

pub fn present(src: &Canvas, dst: &mut Canvas) -> PixelViewport {
    src.present_to_with_mode(dst, Color::BLACK, veyra::ScaleMode::Stretch)
}
