use veyra::{
    AssetStore, Color, Input, Key, RenderQueue, Renderer, Sprite, SpriteDraw, SpriteView, Texture,
    Vec2,
};

fn texture(a: &mut AssetStore, w: usize, pixels: Vec<u32>, center: bool) -> Sprite {
    let h = pixels.len() / w;
    let id = a.insert_texture(Texture {
        width: w,
        height: h,
        pixels,
    });
    a.full_sprite(
        id,
        if center {
            ((w / 2) as _, (h / 2) as _)
        } else {
            (0, 0)
        },
    )
    .unwrap()
}

fn art(a: &mut AssetStore, rows: &[&str]) -> Sprite {
    texture(
        a,
        rows[0].len(),
        rows.concat()
            .bytes()
            .map(|b| match b {
                b'#' => 0xff070923,
                b'w' => 0xfffaffef,
                b'b' => 0xff5264cf,
                b'c' => 0xff47fafa,
                b'r' => 0xffff366b,
                b'o' => 0xffffaf51,
                b'p' => 0xff87277b,
                _ => 0,
            })
            .collect(),
        true,
    )
}

fn sky(a: &mut AssetStore) -> Sprite {
    let mut pixels = vec![];
    for y in 0..72 {
        for x in 0..128 {
            let dx = x - 88i32;
            let dy = y - 31i32;
            let d = dx * dx + dy * dy;
            let band = dy + dx / 4;
            let ring = dx * dx + band * band * 22;
            let mut c = match (y + x / 3) % 120 {
                0..35 => 0x090922,
                35..48 => 0x111039,
                48..58 => 0x211549,
                58..70 => 0x341854,
                70..77 => 0x472062,
                _ => 0x201342,
            };
            if d < 650 {
                c = 0x552267
            }
            if d < 530 {
                c = 0xab367e
            }
            if d < 484 {
                c = if (dx + 10).pow(2) + (dy + 8).pow(2) > 600 {
                    0x3c1b60
                } else {
                    match (dy + 23 + dx / 6 + dx * dx / 100) / 4 {
                        0..3 => 0xffb769,
                        3 => 0xf48568,
                        4..6 => 0xf46276,
                        6 => 0xc23a78,
                        _ => 0x88296d,
                    }
                };
            }
            if (band >= 0 || d >= 484) && (960..1850).contains(&ring) {
                c = match ring {
                    960..1120 => 0xffc692,
                    1120..1400 => 0xe46192,
                    1400..1620 => 0x622165,
                    _ => 0xbe498d,
                }
            }
            pixels.push(0xff000000 | c);
        }
    }
    texture(a, 128, pixels, false)
}

struct Run {
    pos: Vec2,
    shots: Vec<Vec2>,
    enemies: Vec<Vec2>,
    sparks: Vec<(Vec2, Vec2, f32)>,
    time: f32,
    spawn: f32,
    cool: f32,
    shield: f32,
    hp: u32,
    score: u32,
    started: bool,
}

impl Run {
    fn new() -> Self {
        Self {
            pos: Vec2::new(22., 36.),
            shots: vec![],
            enemies: vec![
                Vec2::new(66., 36.),
                Vec2::new(93., 16.),
                Vec2::new(114., 54.),
            ],
            sparks: vec![],
            time: 0.,
            spawn: 1.,
            cool: 0.,
            shield: 0.,
            hp: 3,
            score: 0,
            started: false,
        }
    }

    fn step(&mut self, dt: f32, keys: [bool; 5]) {
        if self.hp == 0 {
            return;
        }
        self.time += dt;
        self.started |= keys.iter().any(|&k| k);
        if !self.started {
            return;
        }
        let [l, r, u, d, fire] = keys.map(|k| k as i32 as f32);
        self.pos.x = (self.pos.x + (r - l) * 65. * dt).clamp(7., 120.);
        self.pos.y = (self.pos.y + (d - u) * 65. * dt).clamp(11., 66.);
        self.cool -= dt;
        self.spawn -= dt;
        self.shield -= dt;
        if fire > 0. && self.cool <= 0. {
            self.shots.push(self.pos + Vec2::new(6., 0.));
            self.cool = 0.13;
        }
        let level = (self.score as f32 / 30.).min(1.);
        if self.spawn <= 0. {
            self.enemies
                .push(Vec2::new(134., 38. + (self.time * 17.).sin() * 26.));
            self.spawn = 1. - level * 0.65;
        }
        for p in &mut self.shots {
            p.x += dt * 112.;
        }
        self.shots.retain(|p| p.x < 134.);
        self.sparks.retain_mut(|(p, v, t)| {
            *p += *v * dt;
            *t -= dt;
            *t > 0.
        });
        let near = |a: Vec2, b: Vec2, w: f32| (a.x - b.x).abs() < w && (a.y - b.y).abs() < 5.;
        self.enemies.retain_mut(|e| {
            e.x -= dt * (24. + level * 32.);
            e.y = (e.y + dt * 13. * (self.time * 5. + e.x * 0.06).sin()).clamp(11., 66.);
            if let Some(i) = self.shots.iter().position(|p| near(*p, *e, 6.)) {
                self.shots.swap_remove(i);
                self.score += 1;
            } else if near(*e, self.pos, 9.) || e.x < 0. {
                if self.shield <= 0. {
                    self.hp -= 1;
                    self.shield = 1.;
                }
            } else {
                return true;
            }
            for i in 0..16 {
                let a = i as f32 * 2.4;
                self.sparks.push((
                    *e,
                    Vec2::new(a.cos(), a.sin()) * (16. + i as f32 * 2.),
                    0.36,
                ));
            }
            false
        });
    }
}

pub struct Game {
    assets: AssetStore,
    queue: RenderQueue,
    background: Sprite,
    ship: Sprite,
    drone: Sprite,
    dot: Sprite,
    glow: Sprite,
    bolt: Sprite,
    run: Run,
}

impl Game {
    pub fn new() -> Self {
        let mut a = AssetStore::new(".");
        let mut game = Self {
            background: sky(&mut a),
            ship: art(
                &mut a,
                &[
                    "bb...........",
                    "bwwb.........",
                    ".bcwwwbb.....",
                    "..bbwwwccc...",
                    "ocwwwwwwwwwww",
                    "..bbwwbbbb...",
                    ".bcwwwbb.....",
                    "bwwb.........",
                    "bb...........",
                ],
            ),
            drone: art(
                &mut a,
                &[
                    "r.......r",
                    ".prrrrpp.",
                    ".roowworp",
                    "rww##ccrr",
                    ".roowworp",
                    ".prrrrpp.",
                    "r.......r",
                ],
            ),
            bolt: art(&mut a, &["cwwwc"]),
            dot: art(&mut a, &["w"]),
            glow: texture(
                &mut a,
                17,
                (0..289i32)
                    .map(|i| {
                        let d = (i % 17 - 8).pow(2) + (i / 17 - 8).pow(2);
                        (((64 - d).max(0).pow(2) as u32 / 32) << 24) | 0xffffff
                    })
                    .collect(),
                true,
            ),
            assets: a,
            queue: RenderQueue::new(),
            run: Run::new(),
        };
        game.pack_atlas();
        game
    }

    // Stack the six generated images vertically. Integer textureLoad needs no padding.
    fn pack_atlas(&mut self) {
        let sprites = [
            &mut self.background,
            &mut self.ship,
            &mut self.drone,
            &mut self.dot,
            &mut self.glow,
            &mut self.bolt,
        ];
        let width = sprites.iter().map(|s| s.region.width).max().unwrap();
        let height = sprites.iter().map(|s| s.region.height).sum::<usize>();
        let mut pixels = vec![0; width * height];
        let mut y = 0;
        for s in &sprites {
            let src = self.assets.texture(s.texture).unwrap();
            for row in src.pixels.chunks_exact(src.width) {
                pixels[y * width..y * width + src.width].copy_from_slice(row);
                y += 1;
            }
        }
        self.assets = AssetStore::new(".");
        let atlas = self.assets.insert_texture(Texture {
            width,
            height,
            pixels,
        });
        let mut top = 0;
        for s in sprites {
            s.texture = atlas;
            s.region.y = top;
            top += s.region.height;
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        if input.is_key_just_pressed(Key::R) {
            self.run = Run::new();
            return;
        }
        let keys = [
            input.is_key_down(Key::Left) || input.is_key_down(Key::A),
            input.is_key_down(Key::Right) || input.is_key_down(Key::D),
            input.is_key_down(Key::Up) || input.is_key_down(Key::W),
            input.is_key_down(Key::Down) || input.is_key_down(Key::S),
            input.is_key_down(Key::Space),
        ];
        self.run.step(dt.min(0.033), keys);
    }

    pub fn draw(&mut self, batch: &mut impl Renderer) {
        let g = &self.run;
        let q = self.queue.begin();
        let mut put = |sprite, x, y, color, alpha| {
            q.push(
                SpriteDraw::new(sprite, Vec2::new(x, y))
                    .with_depth(0.)
                    .with_tint(Color::hex(color))
                    .with_transparency(alpha),
            )
        };
        put(self.background, 0., 0., 0xffffff, 1.);
        for i in 0..78 {
            let x = (i as f32 * 71. - g.time * (4. + (i % 4) as f32 * 8.)).rem_euclid(128.);
            let y = ((i * 43 + i * i * 7) % 72) as f32;
            put(
                self.dot,
                x,
                y,
                0xd7eaff,
                0.5 + 0.35 * (g.time * 3. + i as f32).sin(),
            );
        }
        for p in &g.enemies {
            put(self.glow, p.x, p.y, 0xff0044, 1.);
            put(self.drone, p.x, p.y, 0xffffff, 1.);
        }
        for p in &g.shots {
            put(self.glow, p.x, p.y, 0x00eeff, 1.);
            put(self.bolt, p.x, p.y, 0xffffff, 1.);
        }
        for &(p, _, t) in &g.sparks {
            put(
                self.dot,
                p.x,
                p.y,
                if t > 0.2 { 0xfffeca } else { 0xff6934 },
                t * 4.,
            );
        }
        let p = g.pos;
        if g.hp > 0 {
            put(self.glow, p.x - 7., p.y, 0x22ffff, 1.);
            put(
                self.bolt,
                p.x - 8. + (g.time * 40.).sin(),
                p.y,
                0x33ffff,
                1.,
            );
            put(
                self.ship,
                p.x,
                p.y,
                0xffffff,
                if g.shield > 0. {
                    0.55 + 0.4 * (g.time * 33.).sin()
                } else {
                    1.
                },
            );
        }
        for i in 0..3 {
            put(
                self.bolt,
                6. + i as f32 * 7.,
                4.,
                if i < g.hp { 0x40ffff } else { 0x44326f },
                1.,
            );
        }
        let mut label = |s: &str, x: i32, y: i32, color| {
            for (j, b) in s.bytes().enumerate() {
                let bits = match b {
                    b'0' => 0o75557,
                    b'1' => 0o26227,
                    b'2' => 0o71747,
                    b'3' => 0o71717,
                    b'4' => 0o55711,
                    b'5' => 0o74717,
                    b'6' => 0o74757,
                    b'7' => 0o71111,
                    b'8' => 0o75757,
                    b'9' => 0o75717,
                    b'S' => 0o74717,
                    b'P' => 0o75744,
                    b'A' => 0o25755,
                    b'C' => 0o74447,
                    b'E' => 0o74647,
                    b'R' => 0o75765,
                    b'T' => 0o72222,
                    _ => 0,
                };
                for k in 0..15 {
                    if bits & (1 << (14 - k)) != 0 {
                        put(
                            self.dot,
                            (x + j as i32 * 4 + k % 3) as _,
                            (y + k / 3) as _,
                            color,
                            1.,
                        );
                    }
                }
            }
        };
        label(&format!("{:05}", g.score % 100000), 105, 2, 0xffffff);
        if !g.started {
            label("SPACE", 54, 60, 0x70ffff);
        }
        if g.hp == 0 {
            label("R  RESTART", 44, 34, 0xffffff);
        }
        batch.render_sprites(
            &self.assets,
            self.queue.sorted(),
            SpriteView::Offset(Vec2::ZERO),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::{Canvas, GpuRenderer};
    use wgpu_probe::{BG, H, W, adapter};

    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn atlas_frame_matches_canvas() {
        let mut game = Game::new();
        let mut canvas = Canvas::new(W as usize, H as usize);
        canvas.clear(BG);
        game.draw(&mut canvas);
        let adapter = adapter(None, &veyra::gpu::create_instance());
        let mut renderer =
            GpuRenderer::try_new(&adapter, wgpu::TextureFormat::Rgba8Unorm, W, H, 1024).unwrap();
        renderer.update(|batch| {
            batch.render_sprites(
                &game.assets,
                game.queue.sorted(),
                SpriteView::Offset(Vec2::ZERO),
            )
        });
        assert_eq!(renderer.draw_calls(), 1);
        renderer.verify(&canvas, BG).unwrap();
    }

    #[test]
    fn first_shot_scores() {
        let mut run = Run::new();
        for _ in 0..25 {
            run.step(1. / 60., [false, false, false, false, true]);
        }
        assert_eq!(run.score, 1);
        assert!(!run.sparks.is_empty());
    }

    #[test]
    fn missed_drones_end_run() {
        let mut run = Run::new();
        run.started = true;
        for _ in 0..3 {
            run.enemies = vec![Vec2::new(0., 15.)];
            run.shield = 0.;
            run.step(0.01, [false; 5]);
        }
        assert_eq!(run.hp, 0);
        let t = run.time;
        run.step(0.01, [true; 5]);
        assert_eq!(t, run.time);
    }
}
