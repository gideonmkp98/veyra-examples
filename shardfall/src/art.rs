use crate::battle::Kind;
use veyra::{Canvas, Color, Vec2 as V};

struct Sheet {
    width: usize,
    height: usize,
    pixels: Vec<Color>,
}
impl Sheet {
    fn read(bytes: &[u8]) -> Self {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().unwrap();
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut buf).unwrap();
        let pixels = buf[..info.buffer_size()]
            .chunks_exact(info.color_type.samples())
            .map(|p| Color::rgba(p[0], p[1], p[2], p.get(3).copied().unwrap_or(255)))
            .collect();
        Self {
            pixels,
            width: info.width as usize,
            height: info.height as usize,
        }
    }
}
pub struct Art {
    pub map: Vec<u32>,
    heroes: Sheet,
    units: Sheet,
}
impl Art {
    pub fn new() -> Self {
        let bg = Sheet::read(include_bytes!("../assets/arena.png"));
        let mut map = Vec::with_capacity(1280 * 720);
        for y in 0..720 {
            for x in 0..1280 {
                let p = bg.pixels[(y * bg.height / 720) * bg.width + x * bg.width / 1280];
                map.push(
                    Color::hex(0x062237)
                        .with_alpha(42)
                        .blend_over_rgb(p.to_rgb_u32()),
                );
            }
        }
        Self {
            map,
            heroes: Sheet::read(include_bytes!("../assets/heroes.png")),
            units: Sheet::read(include_bytes!("../assets/units.png")),
        }
    }
    pub fn sprite(&self, c: &mut Canvas, kind: Kind, foot: V, h: f32, left: bool, red: bool) {
        // Normalized crop and horizontal foot anchor per sprite.
        let (sheet, x0, y0, x1, y1, anchor) = match kind {
            Kind::Kiro => (&self.heroes, 0., 0.09, 0.507, 0.97, 0.41),
            Kind::Vesper => (&self.heroes, 0.508, 0.02, 1., 0.96, 0.43),
            Kind::Guard => (&self.units, 0.04, 0.16, 0.27, 0.88, 0.5),
            Kind::Tower => (&self.units, 0.39, 0., 0.61, 0.98, 0.5),
            Kind::Core => (&self.units, 0.68, 0.05, 0.98, 0.97, 0.5),
        };
        let flip = if kind == Kind::Guard { !left } else { left };
        let w = (h * sheet.width as f32 * (x1 - x0) / (sheet.height as f32 * (y1 - y0))).round()
            as usize;
        let start = (foot.x - w as f32 * if flip { 1. - anchor } else { anchor }).round() as isize;
        for y in 0..h as usize {
            let row =
                ((y0 + (y1 - y0) * y as f32 / h) * sheet.height as f32) as usize * sheet.width;
            for x in 0..w {
                let col = ((x0 + (x1 - x0) * x as f32 / w as f32) * sheet.width as f32) as usize;
                let mut p = sheet.pixels[row + col];
                if red && p.b.saturating_sub(p.r) > 30 {
                    p = Color::rgba(p.b, p.g / 3, p.r.saturating_add(35), p.a);
                }
                c.set_pixel(
                    start + if flip { w - 1 - x } else { x } as isize,
                    (foot.y - h).round() as isize + y as isize,
                    p,
                );
            }
        }
    }
}
