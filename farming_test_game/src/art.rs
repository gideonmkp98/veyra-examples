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
pub type Point = (f32, f32);
pub fn iso(u: f32, v: f32, z: f32) -> Point {
    (240. + (u - v) * 18., 63. + (u + v) * 8. - z)
}
pub fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: u32) {
    c.fill_rect(x, y, w, h, Color::hex(color));
}

/// Scanline polygons built from the engine's existing horizontal rectangles.
pub fn poly(c: &mut Canvas, points: &[Point], color: u32) {
    let min_y = points
        .iter()
        .map(|p| p.1.floor() as i32)
        .min()
        .unwrap_or(0)
        .max(0);
    let max_y = points
        .iter()
        .map(|p| p.1.ceil() as i32)
        .max()
        .unwrap_or(0)
        .min(c.height as i32);
    for y in min_y..max_y {
        let sy = y as f32 + 0.5;
        let mut hits = Vec::with_capacity(points.len());
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            if (a.1 <= sy && b.1 > sy) || (b.1 <= sy && a.1 > sy) {
                hits.push(a.0 + (sy - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        hits.sort_by(f32::total_cmp);
        for pair in hits.as_chunks::<2>().0 {
            let x = pair[0].ceil().max(0.);
            let end = pair[1].ceil().min(c.width as f32);
            rect(c, x, y as f32, end - x, 1., color);
        }
    }
}
pub fn line(c: &mut Canvas, a: Point, b: Point, color: u32) {
    let color = Color::hex(color);
    let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()).ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        c.set_pixel(
            (a.0 + (b.0 - a.0) * t).round() as isize,
            (a.1 + (b.1 - a.1) * t).round() as isize,
            color,
        );
    }
}
pub fn oval(c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, color: u32) {
    for dy in -(ry as i32)..=(ry as i32) {
        let span = (1. - (dy as f32 / ry).powi(2)).max(0.).sqrt() * rx;
        rect(
            c,
            (x - span).round(),
            y + dy as f32,
            (span * 2.).round() + 1.,
            1.,
            color,
        );
    }
}
pub fn tile(c: &mut Canvas, u: f32, v: f32, size: f32, color: u32) {
    poly(
        c,
        &[
            iso(u, v, 0.),
            iso(u + size, v, 0.),
            iso(u + size, v + size, 0.),
            iso(u, v + size, 0.),
        ],
        color,
    );
}
pub fn block(c: &mut Canvas, u: f32, v: f32, w: f32, d: f32, z: f32, colors: [u32; 3]) {
    poly(
        c,
        &[
            iso(u, v + d, 0.),
            iso(u + w, v + d, 0.),
            iso(u + w, v + d, z),
            iso(u, v + d, z),
        ],
        colors[1],
    );
    poly(
        c,
        &[
            iso(u + w, v, 0.),
            iso(u + w, v + d, 0.),
            iso(u + w, v + d, z),
            iso(u + w, v, z),
        ],
        colors[2],
    );
    poly(
        c,
        &[
            iso(u, v, z),
            iso(u + w, v, z),
            iso(u + w, v + d, z),
            iso(u, v + d, z),
        ],
        colors[0],
    );
}
pub fn present(source: &Canvas, target: &mut Canvas) {
    target.clear(Color::hex(0xD6E0CF));
    let fit = (target.width as f64 / source.width as f64)
        .min(target.height as f64 / source.height as f64);
    let scale = if fit >= 1. { fit.floor() } else { fit };
    let w = ((source.width as f64 * scale) as usize)
        .max(1)
        .min(target.width);
    let h = ((source.height as f64 * scale) as usize)
        .max(1)
        .min(target.height);
    let left = (target.width - w) / 2;
    let top = (target.height - h) / 2;
    for y in 0..h {
        for x in 0..w {
            target.set_pixel(
                (left + x) as isize,
                (top + y) as isize,
                Color::hex(
                    source.pixels[(y * source.height / h) * source.width + x * source.width / w],
                ),
            );
        }
    }
}
