pub fn text(c: &mut Canvas, value: &str, x: f32, y: f32, scale: f32, color: u32) {
    let color = Color::hex(color);
    for (index, ch) in value.chars().enumerate() {
        for (row, bits) in glyph(ch).iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    c.fill_rect(
                        x + (index * 6 + col) as f32 * scale,
                        y + row as f32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        _ => [0; 7],
    }
}

use veyra::{Canvas, Color};

pub fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: u32) {
    c.fill_rect(x, y, w, h, Color::hex(color));
}
pub fn line(c: &mut Canvas, a: (f32, f32), b: (f32, f32), color: u32) {
    let color = Color::hex(color);
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil() as usize;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        c.set_pixel(
            (a.0 + (b.0 - a.0) * t) as isize,
            (a.1 + (b.1 - a.1) * t) as isize,
            color,
        );
    }
}
pub fn disc(c: &mut Canvas, x: f32, y: f32, r: i32, color: u32) {
    let color = Color::hex(color);
    for dy in -r..=r {
        let span = ((r * r - dy * dy) as f32).sqrt() as i32;
        c.fill_rect(
            x - span as f32,
            y + dy as f32,
            (span * 2 + 1) as f32,
            1.,
            color,
        );
    }
}
pub fn tint(color: u32, t: f32) -> u32 {
    ((((color >> 16) & 255) as f32 * t) as u32) << 16
        | ((((color >> 8) & 255) as f32 * t) as u32) << 8
        | ((color & 255) as f32 * t) as u32
}
#[derive(Clone, Copy)]
pub struct View {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
}
impl View {
    pub fn new(w: usize, h: usize) -> Self {
        let fit = (w as f64 / 640.).min(h as f64 / 400.);
        let scale = if fit >= 1. { fit.floor() } else { fit };
        let width = ((640. * scale) as usize).max(1).min(w);
        let height = ((400. * scale) as usize).max(1).min(h);
        Self {
            left: (w - width) / 2,
            top: (h - height) / 2,
            width,
            height,
        }
    }
    pub fn point(self, x: f32, y: f32) -> Option<(f32, f32)> {
        let x = x - self.left as f32;
        let y = y - self.top as f32;
        if x < 0. || y < 0. || x >= self.width as f32 || y >= self.height as f32 {
            None
        } else {
            Some((x * 640. / self.width as f32, y * 400. / self.height as f32))
        }
    }
}
/// Expand each source row once, then copy repeated rows for integer scaling.
pub fn present(source: &Canvas, target: &mut Canvas) -> View {
    let view = View::new(target.width, target.height);
    target.clear(Color::hex(0x080F14));
    let mut previous = usize::MAX;
    for y in 0..view.height {
        let sy = y * 400 / view.height;
        let offset = (view.top + y) * target.width + view.left;
        if sy == previous {
            target.pixels.copy_within(
                offset - target.width..offset - target.width + view.width,
                offset,
            );
        } else {
            let src = &source.pixels[sy * 640..(sy + 1) * 640];
            let dst = &mut target.pixels[offset..offset + view.width];
            if view.width.is_multiple_of(640) {
                let scale = view.width / 640;
                for (run, pixel) in dst.chunks_exact_mut(scale).zip(src) {
                    run.fill(*pixel);
                }
            } else {
                for (x, pixel) in dst.iter_mut().enumerate() {
                    *pixel = src[x * 640 / view.width];
                }
            }
        }
        previous = sy;
    }
    view
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scaled_pixels_and_mouse_coordinates_agree() {
        let mut source = Canvas::new(640, 400);
        for (i, p) in source.pixels.iter_mut().enumerate() {
            *p = i as u32;
        }
        for (w, h) in [(1280, 800), (1440, 960), (320, 200), (1, 1)] {
            let mut target = Canvas::new(w, h);
            let v = present(&source, &mut target);
            for (x, y) in [
                (0, 0),
                (v.width - 1, v.height - 1),
                (v.width / 2, v.height / 2),
            ] {
                let (mx, my) = v.point((v.left + x) as f32, (v.top + y) as f32).unwrap();
                assert_eq!(
                    target.pixels[(v.top + y) * w + v.left + x],
                    source.pixels[my as usize * 640 + mx as usize]
                );
            }
        }
        assert!(View::new(1440, 960).point(0., 0.).is_none());
    }
}
