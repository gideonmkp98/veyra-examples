use std::f32::consts::TAU;
use veyra::{Canvas, Color};

pub struct Body {
    pub name: String,
    pub color: [f32; 3],
    pub size: f32,
    pub distance: f32,
    pub speed: f32,
    pub angle: f32,
    pub rings: bool,
    pub visible: bool,
}
impl Body {
    fn new(name: &str, color: [f32; 3], size: f32, distance: f32, speed: f32, angle: f32) -> Self {
        Self {
            name: name.into(),
            color,
            size,
            distance,
            speed,
            angle,
            rings: false,
            visible: true,
        }
    }
    pub fn pos(&self, c: &Canvas, zoom: f32) -> [f32; 2] {
        orbit(c, self.distance * zoom, self.angle)
    }
}
pub struct Scene {
    pub bodies: Vec<Body>,
    pub selected: usize,
    pub paused: bool,
    pub tempo: f32,
    pub zoom: f32,
    pub paths: bool,
    pub labels: bool,
    pub stars: usize,
    sky: Canvas,
    seed_count: usize,
}
impl Default for Scene {
    fn default() -> Self {
        let mut bodies = vec![
            Body::new("Sol", [1., 0.58, 0.17], 48., 0., 0., 0.),
            Body::new("Cinder", [1., 0.35, 0.23], 11., 102., 0.53, 2.4),
            Body::new("Mira", [0.18, 0.88, 0.82], 19., 163., 0.25, 4.2),
            Body::new("Aurelia", [1., 0.64, 0.38], 34., 246., 0.12, 0.8),
            Body::new("Nyx", [0.52, 0.49, 1.], 16., 318., 0.07, 3.55),
        ];
        bodies[3].rings = true;
        Self {
            bodies,
            selected: 3,
            paused: false,
            tempo: 1.,
            zoom: 1.,
            paths: true,
            labels: true,
            stars: 1550,
            sky: Canvas::new(1, 1),
            seed_count: 0,
        }
    }
}
fn orbit(c: &Canvas, r: f32, a: f32) -> [f32; 2] {
    let (s, k) = a.sin_cos();
    [
        c.width as f32 * 0.5 + r * (k + 0.13 * s),
        c.height as f32 * 0.51 + r * (0.68 * s - 0.21 * k),
    ]
}
fn rgb(col: [f32; 3], light: f32, white: f32) -> Color {
    let [r, g, b] = col.map(|v| ((v * light + white) * 255.) as u8);
    Color::rgb(r, g, b)
}
impl Scene {
    pub fn advance(&mut self, dt: f32) {
        for body in &mut self.bodies {
            body.angle = (body.angle + body.speed * dt * self.tempo).rem_euclid(TAU);
        }
    }
    pub fn scale(&self, c: &Canvas) -> f32 {
        self.zoom * ((c.width as f32 / 1340.).min(c.height as f32 / 760.)).max(0.25)
    }
    pub fn pick(&mut self, c: &Canvas, [x, y]: [f32; 2]) {
        let zoom = self.scale(c);
        if let Some(i) = self.bodies.iter().rposition(|body| {
            let [u, v] = body.pos(c, zoom);
            body.visible && (x - u).hypot(y - v) < (body.size * zoom).max(12.)
        }) {
            self.selected = i;
        }
    }
    fn sky(&mut self, c: &Canvas) {
        if (c.width, c.height, self.stars) == (self.sky.width, self.sky.height, self.seed_count) {
            return;
        }
        self.sky.resize(c.width, c.height);
        self.seed_count = self.stars;
        for (i, p) in self.sky.pixels.iter_mut().enumerate() {
            let x = (i % c.width) as f32 / c.width as f32 - 0.5;
            let y = (i / c.width) as f32 / c.height as f32 - 0.5;
            let f = (1. - (y + x * 0.76 + (x * 12.).sin() * 0.06).abs() * 2.2)
                .max(0.)
                .powi(3);
            let n = (x * 24. + (y * 13.).sin()).sin() * 0.2 + 0.8;
            *p = Color::rgb(
                (7. + 18. * f * n) as u8,
                (12. + 12. * f) as u8,
                (25. + 42. * f * n) as u8,
            )
            .to_rgb_u32();
        }
        let mut seed = 931u32;
        let mut rnd = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed >> 8
        };
        for i in 0..self.stars {
            let x = (rnd() as usize % c.width) as isize;
            let y = (rnd() as usize % c.height) as isize;
            let color = Color::rgba(193, 217, 255, (rnd() % 175 + 40) as u8);
            self.sky.set_pixel(x, y, color);
            if i % 29 == 0 {
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    self.sky.set_pixel(x + dx, y + dy, color.with_alpha(105));
                }
            }
        }
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        self.sky(c);
        c.pixels.copy_from_slice(&self.sky.pixels);
        let zoom = self.scale(c);
        if self.paths {
            for (i, b) in self
                .bodies
                .iter()
                .enumerate()
                .skip(1)
                .filter(|(_, b)| b.visible)
            {
                let r = b.distance * zoom;
                let steps = (TAU * r * 1.3) as usize;
                for j in 0..steps {
                    let [x, y] = orbit(c, r, TAU * j as f32 / steps as f32);
                    c.set_pixel(
                        x.round() as isize,
                        y.round() as isize,
                        if i == self.selected {
                            Color::rgba(99, 228, 210, 126)
                        } else {
                            Color::rgba(123, 158, 218, 78)
                        },
                    );
                }
            }
        }
        for (i, b) in self.bodies.iter().enumerate().filter(|(_, b)| b.visible) {
            let [cx, cy] = b.pos(c, zoom);
            let r = b.size * zoom;
            let span = (r * if i == 0 { 3.4 } else { 2.1 }).ceil() as isize;
            let (s, k) = b.angle.sin_cos();
            for dy in -span..=span {
                for dx in -span..=span {
                    let x = dx as f32 / r;
                    let y = dy as f32 / r;
                    let d = x * x + y * y;
                    let ry = y + 0.34 * x;
                    let ring = ((x - 0.34 * y).powi(2) + (ry * 3.4).powi(2)).sqrt();
                    let color = if b.rings && (1.4..2.2).contains(&ring) && (d > 1. || ry > 0.) {
                        rgb(b.color, 0.73, 0.21).with_alpha(if (1.91..1.99).contains(&ring) {
                            48
                        } else {
                            (165. + (ring * 61.).sin() * 46.) as u8
                        })
                    } else if d <= 1. {
                        let z = (1. - d).sqrt();
                        let wave = (y * 25. + x * 5. + (x * 5.).sin() * 0.8).sin() * 0.07;
                        if i == 0 {
                            rgb(b.color, 1.05, 0.43 * z + wave)
                        } else {
                            let diffuse = (-x * k * 0.78 - y * s * 0.68 + 0.47 * z).max(0.);
                            rgb(
                                b.color,
                                0.22 + diffuse * (0.86 + wave),
                                0.19 * (1. - z).powi(3),
                            )
                        }
                    } else if i == 0 {
                        rgb(b.color, 1., 0.)
                            .with_alpha((200. * (-2.2 * (d.sqrt() - 1.)).exp()) as u8)
                    } else {
                        continue;
                    };
                    c.set_pixel(cx.round() as isize + dx, cy.round() as isize + dy, color);
                }
            }
        }
    }
}
