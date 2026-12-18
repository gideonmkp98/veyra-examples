use super::assets::{AssetStore, Sprite};
use veyra::{Canvas, Color};
/// CPU blitter with clipping, horizontal flipping and straight-alpha blending.
pub fn blit(
    canvas: &mut Canvas,
    assets: &AssetStore,
    sprite: Sprite,
    anchor: (i32, i32),
    flip: bool,
) {
    let tex = assets.texture(sprite.texture);
    let r = sprite.region;
    let x = anchor.0 - sprite.pivot.0;
    let y = anchor.1 - sprite.pivot.1;
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + r.width as i32).min(canvas.width as i32);
    let y1 = (y + r.height as i32).min(canvas.height as i32);
    for dy in y0..y1 {
        let sy = r.y + (dy - y) as usize;
        for dx in x0..x1 {
            let local = (dx - x) as usize;
            let sx = r.x + if flip { r.width - 1 - local } else { local };
            let color = tex.pixels[sy * tex.width + sx];
            let alpha = color >> 24;
            if alpha == 0 {
                continue;
            }
            let dest = &mut canvas.pixels[dy as usize * canvas.width + dx as usize];
            *dest = if alpha == 255 {
                color & 0xFFFFFF
            } else {
                blend(color, *dest)
            };
        }
    }
}
fn blend(src: u32, dst: u32) -> u32 {
    Color::from_argb_u32(src).blend_over_rgb(dst)
}
#[derive(Clone, Copy)]
pub struct Draw {
    pub sprite: Sprite,
    pub x: f32,
    pub y: f32,
    pub depth: f32,
    pub flip: bool,
}
pub fn draw_sorted(
    canvas: &mut Canvas,
    assets: &AssetStore,
    queue: &mut [Draw],
    camera: (i32, i32),
) {
    queue.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    for draw in queue {
        blit(
            canvas,
            assets,
            draw.sprite,
            (
                draw.x.round() as i32 - camera.0,
                draw.y.round() as i32 - camera.1,
            ),
            draw.flip,
        );
    }
}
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

/// Nearest-neighbor scaling, copying repeated rows once rendered.
pub fn present(src: &Canvas, dst: &mut Canvas) {
    let (w, h) = (dst.width, dst.height);
    let mut previous = usize::MAX;
    for y in 0..h {
        let sy = y * src.height / h;
        let offset = y * w;
        if sy == previous {
            dst.pixels
                .copy_within(offset - dst.width..offset - dst.width + w, offset);
        } else {
            let row = &src.pixels[sy * src.width..(sy + 1) * src.width];
            let output = &mut dst.pixels[offset..offset + w];
            if w.is_multiple_of(src.width) {
                for (run, color) in output.chunks_exact_mut(w / src.width).zip(row) {
                    run.fill(*color);
                }
            } else {
                for (x, color) in output.iter_mut().enumerate() {
                    *color = row[x * src.width / w];
                }
            }
        }
        previous = sy;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_compositing_is_correct() {
        assert_eq!(blend(0x80FF0000, 0x0000FF), 0x80007F);
        assert_eq!(blend(0x00FFFFFF, 0x123456), 0x123456);
    }
    #[test]
    fn clipping_and_flip_are_safe() {
        let mut store =
            AssetStore::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
        let id = store.load("Tilesets/Grass_free.png").unwrap();
        let s = store
            .sprite(
                id,
                super::super::assets::Region {
                    x: 16,
                    y: 0,
                    width: 16,
                    height: 16,
                },
                (0, 0),
            )
            .unwrap();
        let mut c = Canvas::new(16, 16);
        blit(&mut c, &store, s, (0, 0), false);
        let original = c.pixels.clone();
        blit(&mut c, &store, s, (0, 0), true);
        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(c.pixels[y * 16 + x], original[y * 16 + 15 - x]);
            }
        }
        blit(&mut c, &store, s, (-100, -100), false);
        blit(&mut c, &store, s, (-8, -8), false);
    }
}
