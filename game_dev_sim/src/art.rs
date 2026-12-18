use crate::{
    H, W,
    catalog::Upgrade,
    desktop::{Desktop, Screen},
    label,
    studio::Studio,
    viewport,
};
use veyra::{Canvas, Color};
pub fn center(c: &mut Canvas, x: usize, y: usize, title: &str, size: usize, color: u32) {
    label(
        c,
        x - (title.len() * 6 - 1) * size / 2,
        y,
        title,
        size,
        color,
    );
}

use std::io::Cursor;
pub const CLEAR: u32 = u32::MAX;

struct Image {
    w: usize,
    h: usize,
    pixels: Vec<u8>,
    channels: usize,
}
impl Image {
    fn load(bytes: &[u8]) -> Self {
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert!(matches!(
            info.color_type,
            png::ColorType::Rgb | png::ColorType::Rgba
        ));
        Self {
            w: info.width as usize,
            h: info.height as usize,
            channels: info.color_type.samples(),
            pixels,
        }
    }
    fn chair() -> Self {
        let mut img = Self::load(include_bytes!("../assets/aero.png"));
        assert_eq!(img.channels, 4);
        // Spaar de monitor rechtsboven en laat de vloerschaduw zacht uitlopen.
        for (i, pixel) in img.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % img.w, i / img.w);
            let edge = (149 * 3 + y.saturating_sub(85 * 3)).min(img.w);
            let fade = if y < 90 * 3 { 12 } else { 45 };
            let distance = edge.saturating_sub(x).min(img.h - y).min(x).min(y);
            pixel[3] = (pixel[3] as usize * distance.min(fade) / fade) as u8;
        }
        img
    }

    // Weeg bronpixels naar hun oppervlak en transparantie.
    fn blit(
        &self,
        out: &mut Canvas,
        area: (usize, usize, usize, usize),
        rows: std::ops::Range<usize>,
    ) {
        let (left, top, w, h) = area;
        let height = rows.len();
        for y in 0..h {
            let ya = y * height;
            let yb = ya + height;
            for x in 0..w {
                let xa = x * self.w;
                let xb = xa + self.w;
                let mut sum = [0_u64; 4];
                for j in ya / h..yb.div_ceil(h) {
                    let dy = yb.min((j + 1) * h) - ya.max(j * h);
                    for i in xa / w..xb.div_ceil(w) {
                        let dx = xb.min((i + 1) * w) - xa.max(i * w);
                        let pos = ((rows.start + j) * self.w + i) * self.channels;
                        let p = &self.pixels[pos..pos + self.channels];
                        let weight = (dx * dy) as u64 * u64::from(p.get(3).copied().unwrap_or(255));
                        for k in 0..3 {
                            sum[k] += weight * u64::from(p[k]);
                        }
                        sum[3] += weight;
                    }
                }
                let [r, g, b, a] = sum;
                if a > 0 {
                    let channel = |v: u64| ((v + a / 2) / a) as u8;
                    let ink = Color::rgba(
                        channel(r),
                        channel(g),
                        channel(b),
                        (a / (self.w * height) as u64) as u8,
                    );
                    let dst = &mut out.pixels[(top + y) * out.width + left + x];
                    *dst = ink.blend_over_rgb(*dst);
                }
            }
        }
    }
}
struct Sources {
    office: Image,
    prism: Image,
    aero: Image,
    sky: Image,
    covers: Image,
}
#[derive(Clone, Copy, PartialEq)]
struct OfficeLook {
    prism: bool,
    aero: bool,
}

struct Scaled {
    look: OfficeLook,
    room: Canvas,
    title: Canvas,
    covers: [Canvas; 3],
    columns: Vec<usize>,
}
impl Scaled {
    fn new(src: &Sources, width: usize, height: usize, look: OfficeLook) -> Self {
        let (ox, oy, w, h) = viewport(width, height);
        let mut room = Canvas::new(width, height);
        let rows = (src.sky.w * height / width).clamp(1, src.sky.h);
        let first = (src.sky.h - rows) / 2;
        src.sky
            .blit(&mut room, (0, 0, width, height), first..first + rows);
        let mut title = Canvas::new(width, height);
        title.pixels.copy_from_slice(&room.pixels);
        for (c, x, y, width, height) in [
            (&mut room, 220, 86, 720, 560),
            (&mut title, 292, 138, 576, 448),
        ] {
            src.office.blit(
                c,
                (
                    ox + x * w / W,
                    oy + y * h / H,
                    width * w / W,
                    height * h / H,
                ),
                0..src.office.h,
            );
            // De stoel ligt voor de monitor en wordt daarom als laatste getekend.
            for (owned, patch, px, py) in [
                (look.prism, &src.prism, 320, 140),
                (look.aero, &src.aero, 220, 206),
            ] {
                if !owned {
                    continue;
                }
                let sx = |u: usize| width * w / W * u / src.office.w;
                let sy = |v: usize| height * h / H * v / src.office.h;
                let (u, v) = (px * 3, py * 3);
                let area = (
                    ox + x * w / W + sx(u),
                    oy + y * h / H + sy(v),
                    sx(u + patch.w) - sx(u),
                    sy(v + patch.h) - sy(v),
                );
                patch.blit(c, area, 0..patch.h);
            }
        }
        let covers = std::array::from_fn(|i| {
            let mut c = Canvas::new(272 * w / W, 126 * h / H);
            let slice = src.covers.h / 3;
            src.covers.blit(
                &mut c,
                (0, 0, 272 * w / W, 126 * h / H),
                i * slice + 3..(i + 1) * slice - 3,
            );
            c
        });
        Self {
            look,
            room,
            title,
            covers,
            columns: (0..w).map(|x| x * W / w).collect(),
        }
    }
}
#[derive(Default)]
pub struct Artwork {
    sources: Option<Sources>,
    cache: Option<Scaled>,
    last_screen: Option<Screen>,
    last_ui: Vec<u32>,
    last_covers: Vec<(usize, usize, usize)>,
}
impl Artwork {
    pub fn present(&mut self, c: &mut Canvas, ui: &Canvas, desktop: &Desktop, studio: &Studio) {
        let look = OfficeLook {
            prism: studio.owns(Upgrade::Prism),
            aero: studio.owns(Upgrade::Aero),
        };
        let (ox, oy, w, h) = viewport(c.width, c.height);
        let src = self.sources.get_or_insert_with(|| Sources {
            aero: Image::chair(),
            prism: Image::load(include_bytes!("../assets/prism24.png")),
            office: Image::load(include_bytes!("../office.png")),
            sky: Image::load(include_bytes!("../skyline.png")),
            covers: Image::load(include_bytes!("../covers.png")),
        });
        if self
            .cache
            .as_ref()
            .is_none_or(|a| a.look != look || (a.room.width, a.room.height) != (c.width, c.height))
        {
            self.cache = Some(Scaled::new(src, c.width, c.height, look));
            self.last_screen = None;
        }
        let art = self.cache.as_ref().unwrap();
        let back = if desktop.screen == Screen::Menu {
            &art.title
        } else {
            &art.room
        };
        let dim = desktop.screen == Screen::Computer;
        let refresh =
            self.last_screen != Some(desktop.screen) || self.last_covers != desktop.covers;
        if refresh {
            c.pixels.copy_from_slice(&back.pixels);
            if dim {
                for p in &mut c.pixels {
                    *p = (*p & 0xfcfcfc) >> 2;
                }
            }
            self.last_ui.resize(W * H, CLEAR);
            self.last_screen = Some(desktop.screen);
            self.last_covers.clone_from(&desktop.covers);
        }
        // Veyra behoudt de canvasbuffer tussen frames. Schaal alleen gewijzigde rijen.
        for (y, row) in ui.pixels.as_chunks::<W>().0.iter().enumerate() {
            let previous = &mut self.last_ui[y * W..][..W];
            if !refresh && previous == row {
                continue;
            }
            previous.copy_from_slice(row);
            for dy in (y * h).div_ceil(H)..((y + 1) * h).div_ceil(H) {
                let start = (oy + dy) * c.width;
                let dst = &mut c.pixels[start..start + c.width];
                if matches!(
                    desktop.screen,
                    Screen::Office | Screen::Computer | Screen::Performance
                ) && row[0] != CLEAR
                    && row[W - 1] == row[0]
                {
                    dst[..ox].fill(row[0]);
                    dst[ox + w..].fill(row[0]);
                }
                let bg = &back.pixels[start + ox..][..w];
                for (x, p) in dst[ox..ox + w].iter_mut().enumerate() {
                    let ink = row[art.columns[x]];
                    *p = if ink != CLEAR {
                        ink
                    } else if dim {
                        (bg[x] & 0xfcfcfc) >> 2
                    } else {
                        bg[x]
                    };
                }
            }
        }
        for &(x, y, id) in &desktop.covers {
            let cover = &art.covers[id];
            for (dy, line) in cover.pixels.chunks_exact(cover.width).enumerate() {
                let pos = (oy + y * h / H + dy) * c.width + ox + x * w / W;
                c.pixels[pos..pos + line.len()].copy_from_slice(line);
            }
        }
    }
}

#[test]
fn transparent_pixels_do_not_tint_edges() {
    let image = Image {
        w: 2,
        h: 1,
        channels: 4,
        pixels: vec![255, 0, 0, 255, 0, 255, 0, 0],
    };
    let mut c = Canvas::new(1, 1);
    c.clear(Color::BLUE);
    image.blit(&mut c, (0, 0, 1, 1), 0..1);
    assert_eq!(c.pixels[0], Color::rgba(255, 0, 0, 127).blend_over_rgb(255));
}
