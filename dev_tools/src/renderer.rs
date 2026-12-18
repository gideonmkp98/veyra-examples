use imgui::{DrawCmd, DrawData, DrawVert, TextureId};
use veyra::{Canvas, Color};

pub struct Renderer {
    alpha: Vec<u8>,
    width: usize,
    height: usize,
}

impl Renderer {
    pub fn new(ctx: &mut imgui::Context) -> Self {
        let fonts = ctx.fonts();

        let texture = fonts.build_alpha8_texture();
        let renderer = Self {
            alpha: texture.data.to_vec(),
            width: texture.width as usize,
            height: texture.height as usize,
        };
        fonts.tex_id = TextureId::new(1);
        fonts.clear_tex_data();
        renderer
    }

    pub fn render(&self, canvas: &mut Canvas, data: &DrawData) {
        if data.draw_lists_count() == 0 {
            return;
        }
        for list in data.draw_lists() {
            for cmd in list.commands() {
                let DrawCmd::Elements {
                    count,
                    cmd_params: p,
                } = cmd
                else {
                    continue;
                };
                if p.texture_id.id() != 1 {
                    continue;
                }
                let vertices = &list.vtx_buffer()[p.vtx_offset..];
                for indices in list.idx_buffer()[p.idx_offset..p.idx_offset + count]
                    .as_chunks::<3>()
                    .0
                {
                    self.triangle(
                        canvas,
                        [0, 1, 2].map(|i| vertices[indices[i] as usize]),
                        p.clip_rect,
                    );
                }
            }
        }
    }

    fn triangle(&self, c: &mut Canvas, mut v: [DrawVert; 3], clip: [f32; 4]) {
        let mut area = edge(v[0].pos, v[1].pos, v[2].pos);
        if area == 0. {
            return;
        }
        if area < 0. {
            v.swap(1, 2);
            area = -area;
        }
        let [a, b, d] = v;
        let bounds = |i: usize, limit: usize| {
            let lo = a.pos[i].min(b.pos[i]).min(d.pos[i]).max(clip[i]);
            let hi = a.pos[i].max(b.pos[i]).max(d.pos[i]).min(clip[i + 2]);
            lo.floor() as usize..(hi.ceil() as usize).min(limit)
        };
        let xs = bounds(0, c.width);
        let ys = bounds(1, c.height);
        let edges = [(b.pos, d.pos), (d.pos, a.pos), (a.pos, b.pos)];
        let inclusive = edges.map(|(p, q)| p[1] > q[1] || (p[1] == q[1] && p[0] < q[0]));
        let flat = a.col == b.col && b.col == d.col;
        let solid = flat && a.uv == b.uv && b.uv == d.uv;
        let sample = |[u, v]: [f32; 2]| {
            let x = ((u * self.width as f32) as usize).min(self.width - 1);
            let y = ((v * self.height as f32) as usize).min(self.height - 1);
            self.alpha[y * self.width + x]
        };
        let fill = sample(a.uv);
        if solid && xs.len() * ys.len() > 512 {
            let [r, g, b, a] = a.col;
            let col = Color::rgba(r, g, b, ((a as u16 * fill as u16 + 127) / 255) as u8);
            for y in ys {
                let cy = y as f32 + 0.5;
                let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
                for (p, q) in edges {
                    if cy >= p[1].min(q[1]) && cy < p[1].max(q[1]) {
                        let x = p[0] + (cy - p[1]) * (q[0] - p[0]) / (q[1] - p[1]);
                        left = left.min(x);
                        right = right.max(x);
                    }
                }
                let lo = xs.start.max((left - 0.5).ceil() as usize);
                let hi = xs.end.min((right - 0.5).ceil() as usize);
                if lo < hi {
                    let span = &mut c.pixels[y * c.width + lo..y * c.width + hi];
                    if col.a == 255 {
                        span.fill(col.to_rgb_u32());
                    } else {
                        for p in span {
                            *p = col.blend_over_rgb(*p);
                        }
                    }
                }
            }
            return;
        }
        for y in ys {
            for x in xs.clone() {
                let point = [x as f32 + 0.5, y as f32 + 0.5];
                let w = edges.map(|(p, q)| edge(p, q, point));
                if (0..3).any(|i| w[i] < 0. || (w[i] == 0. && !inclusive[i])) {
                    continue;
                }
                let mix = |p: f32, q: f32, r: f32| (w[0] * p + w[1] * q + w[2] * r) / area;
                let coverage = if solid {
                    fill
                } else {
                    sample([0, 1].map(|i| mix(a.uv[i], b.uv[i], d.uv[i])))
                };
                if coverage == 0 {
                    continue;
                }
                let [r, g, b, alpha] = if flat {
                    a.col
                } else {
                    [0, 1, 2, 3]
                        .map(|i| mix(a.col[i] as f32, b.col[i] as f32, d.col[i] as f32) as u8)
                };
                let ink = Color::rgba(
                    r,
                    g,
                    b,
                    ((alpha as u16 * coverage as u16 + 127) / 255) as u8,
                );
                let pixel = &mut c.pixels[y * c.width + x];
                *pixel = ink.blend_over_rgb(*pixel);
            }
        }
    }
}

fn edge(a: [f32; 2], b: [f32; 2], p: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

#[test]
fn shared_diagonal_is_blended_once_and_clipped() {
    let mut c = Canvas::new(5, 5);
    let renderer = Renderer {
        alpha: vec![255],
        width: 1,
        height: 1,
    };
    let [a, b, d, e] = [[0., 0.], [5., 0.], [5., 5.], [0., 5.]].map(|pos| DrawVert {
        pos,
        uv: [0., 0.],
        col: [255, 0, 0, 128],
    });
    for t in [[a, b, d], [a, d, e]] {
        renderer.triangle(&mut c, t, [1., 1., 4., 4.]);
    }
    for (i, p) in c.pixels.iter().enumerate() {
        assert_eq!(
            *p,
            if (1..4).contains(&(i % 5)) && (1..4).contains(&(i / 5)) {
                0x800000
            } else {
                0
            }
        );
    }
}
