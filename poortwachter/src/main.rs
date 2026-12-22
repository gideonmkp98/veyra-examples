mod art;
use veyra::{Canvas, Cooldown, Game, Input, Key, MouseButton, Vec2, WindowConfig, run_game};
const V: fn(f32, f32) -> Vec2 = Vec2::new;
const HOME: Vec2 = Vec2::new(220., 370.);
const W: usize = 1152;
const H: usize = 768;

struct Guard {
    pos: Vec2,
    hp: u8,
    awake: bool,
}
struct World {
    name: &'static str,
    gate: Vec2,
    gold: Vec<Vec2>,
    guards: Vec<Guard>,
    blocks: Vec<(Vec2, f32)>,
}
impl World {
    fn load(mist: bool) -> Self {
        let (name, gate, gold, positions, blocks) = if mist {
            (
                "NEVELBAAI",
                V(150., 390.),
                vec![V(390., 185.), V(965., 340.), V(645., 595.)],
                vec![
                    V(335., 270.),
                    V(540., 470.),
                    V(675., 240.),
                    V(915., 430.),
                    V(855., 560.),
                    V(970., 200.),
                ],
                vec![
                    (V(462., 390.), 56.),
                    (V(790., 295.), 56.),
                    (V(271., 535.), 34.),
                    (V(745., 505.), 34.),
                ],
            )
        } else {
            (
                "ZONNEHAVEN",
                V(990., 393.),
                vec![V(535., 205.), V(850., 555.), V(215., 570.)],
                vec![V(406., 550.), V(645., 250.), V(835., 460.), V(880., 185.)],
                vec![
                    (V(220., 270.), 97.),
                    (V(552., 446.), 34.),
                    (V(790., 300.), 34.),
                ],
            )
        };
        Self {
            name,
            gate,
            gold,
            blocks,
            guards: positions
                .into_iter()
                .map(|pos| Guard {
                    pos,
                    hp: if mist { 3 } else { 2 },
                    awake: false,
                })
                .collect(),
        }
    }
    fn walk(&self, p: Vec2) -> Vec2 {
        walk(p, &self.blocks)
    }
}
fn walk(mut p: Vec2, blocks: &[(Vec2, f32)]) -> Vec2 {
    for &(center, r) in blocks {
        let d = p - center;
        if d.length() < r {
            p = center
                + if d == Vec2::ZERO {
                    Vec2::DOWN
                } else {
                    d.normalized()
                } * r;
        }
    }
    p.clamp(V(107., 143.), V(1045., 632.))
}
struct Bolt {
    p: Vec2,
    velocity: Vec2,
}
struct Run {
    worlds: [World; 2],
    active: usize,
    player: Vec2,
    hp: u8,
    shield: f32,
    cooldown: Cooldown,
    bolts: Vec<Bolt>,
    sparks: Vec<(Vec2, f32)>,
    time: f32,
    left: bool,
    moving: bool,
    won: bool,
    paused: bool,
}
impl Run {
    fn new() -> Self {
        Self {
            worlds: [World::load(false), World::load(true)],
            active: 0,
            player: HOME,
            hp: 5,
            shield: 0.,
            cooldown: Cooldown::new(0.24),
            bolts: vec![],
            sparks: vec![],
            time: 0.,
            left: false,
            moving: false,
            won: false,
            paused: false,
        }
    }
    fn world(&self) -> &World {
        &self.worlds[self.active]
    }
    fn total(&self) -> usize {
        6 - self.worlds.iter().map(|w| w.gold.len()).sum::<usize>()
    }
    fn near_gate(&self) -> bool {
        self.player.distance_to(self.world().gate) < 80.
    }
    fn travel(&mut self) {
        if !self.near_gate() {
            return;
        }
        self.active = 1 - self.active;
        self.player = self.world().gate + V(if self.active == 1 { 52. } else { -52. }, 0.);
        self.shield = 1.5;
        self.bolts.clear();
        self.sparks.clear();
    }
    fn tick(&mut self, dt: f32, dir: Vec2, aim: Option<Vec2>) {
        self.time += dt;
        self.shield -= dt;
        self.cooldown.update(dt);
        self.moving = dir != Vec2::ZERO;
        if dir.x != 0. {
            self.left = dir.x < 0.;
        }
        self.player = self
            .world()
            .walk(self.player + dir.normalized() * dt * 218.);
        let p = self.player;
        let world = &mut self.worlds[self.active];
        world.gold.retain(|&g| g.distance_to(p) > 40.);
        if let Some(mut target) = aim
            && self.cooldown.is_ready()
        {
            if target == Vec2::ZERO
                && let Some(g) = world
                    .guards
                    .iter()
                    .filter(|g| g.pos.distance_to(p) < 295.)
                    .min_by(|a, b| a.pos.distance_to(p).total_cmp(&b.pos.distance_to(p)))
            {
                target = g.pos - p;
            }
            if target != Vec2::ZERO && self.cooldown.try_trigger() {
                self.left = target.x < 0.;
                self.bolts.push(Bolt {
                    p,
                    velocity: target.normalized() * 580.,
                });
            }
        }
        self.sparks.retain_mut(|(_, age)| {
            *age += dt;
            *age < 0.4
        });
        self.bolts.retain_mut(|b| {
            let step = b.velocity * dt;
            if let Some(g) = world.guards.iter_mut().find(|g| {
                let t = ((g.pos - b.p).dot(step) / step.length_squared().max(0.001)).clamp(0., 1.);
                g.hp > 0 && g.pos.distance_to(b.p + step * t) < 31.
            }) {
                g.hp -= 1;
                g.awake = true;
                if g.hp == 0 {
                    self.sparks.push((g.pos, 0.));
                }
                return false;
            }
            b.p += step;
            (0.0..W as f32).contains(&b.p.x) && (0.0..H as f32).contains(&b.p.y)
        });
        world.guards.retain(|g| g.hp > 0);
        for g in &mut world.guards {
            let d = p - g.pos;
            g.awake |= d.length() < if self.active == 0 { 245. } else { 320. };
            if g.awake {
                g.pos = walk(
                    g.pos + d.normalized() * dt * (79. + self.active as f32 * 32.),
                    &world.blocks,
                );
                if g.pos.distance_to(p) < 42. && self.shield <= 0. {
                    self.hp -= 1;
                    self.shield = 1.3;
                    g.pos = walk(g.pos - d.normalized() * 65., &world.blocks);
                }
            }
        }
        self.won =
            self.hp > 0 && self.active == 0 && self.total() == 6 && p.distance_to(HOME) < 74.;
    }
}
struct App {
    run: Run,
    art: art::Art,
    frame: Canvas,
    scale: Vec2,
}
impl Game for App {
    fn update(&mut self, dt: f32, input: &Input) {
        let r = &mut self.run;
        if r.won || r.hp == 0 {
            if input.is_key_just_pressed(Key::R) {
                *r = Run::new();
            }
            return;
        }
        if input.is_key_just_pressed(Key::P) {
            r.paused = !r.paused;
        }
        if r.paused {
            return;
        }
        if input.is_key_just_pressed(Key::E) {
            r.travel();
        }
        let key = |k| input.is_key_down(k) as u8 as f32;
        let dir = V(key(Key::D) - key(Key::A), key(Key::S) - key(Key::W));
        let aim = if input.is_mouse_down(MouseButton::Left)
            || input.is_mouse_just_pressed(MouseButton::Left)
        {
            Some(
                V(
                    input.mouse_x() * self.scale.x,
                    input.mouse_y() * self.scale.y + 18.,
                ) - r.player,
            )
        } else if input.is_key_down(Key::Space) {
            Some(Vec2::ZERO)
        } else {
            None
        };
        r.tick(dt, dir, aim);
    }
    fn draw(&mut self, c: &mut Canvas) {
        self.scale = V(W as f32 / c.width as f32, H as f32 / c.height as f32);
        self.art.render(&mut self.frame, &self.run);
        sprite_example::graphics::renderer::present(&self.frame, c);
    }
}
fn main() -> Result<(), String> {
    let app = App {
        run: Run::new(),
        art: art::Art::load()?,
        frame: Canvas::new(W, H),
        scale: Vec2::ONE,
    };
    run_game(
        WindowConfig::new("Veyra | Poortwachter", W as u32, H as u32).with_target_fps(Some(60)),
        app,
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        let mut r = Run::new();
        r.travel();
        assert_eq!(r.active, 0);
        for i in [0, 1] {
            assert_eq!(r.active, i);
            for pos in r.world().gold.clone() {
                r.player = pos;
                r.tick(0.01, Vec2::ZERO, None);
            }
            assert!(r.world().gold.is_empty());
            r.player = r.world().gate;
            r.travel();
        }
        assert_eq!(r.total(), 6);
        assert!(!r.won);
        r.player = HOME;
        r.tick(0.01, Vec2::ZERO, None);
        assert!(r.won);
    }
    #[test]
    fn playable_route() {
        let mut r = Run::new();
        for points in [
            vec![
                V(215., 570.),
                V(410., 330.),
                V(535., 205.),
                V(690., 360.),
                V(850., 555.),
                V(990., 393.),
            ],
            vec![
                V(390., 185.),
                V(595., 185.),
                V(645., 595.),
                V(915., 565.),
                V(965., 340.),
                V(665., 350.),
                V(525., 230.),
                V(150., 390.),
            ],
            vec![V(710., 375.), V(410., 370.), HOME],
        ] {
            for point in points {
                for _ in 0..300 {
                    let dir = point - r.player;
                    if dir.length() < 5. || r.won {
                        break;
                    }
                    r.tick(1. / 60., dir, Some(Vec2::ZERO));
                    assert!(r.hp > 0);
                }
                assert!(
                    r.player.distance_to(point) < 5. || r.won,
                    "{:?} -> {:?}",
                    r.player,
                    point
                );
            }
            r.travel();
        }
        assert!(r.won);
    }
    #[test]
    fn combat() {
        let mut r = Run::new();
        for _ in 0..120 {
            r.tick(0.016, Vec2::ZERO, Some(Vec2::ZERO));
        }
        assert!(r.world().guards.len() < 4);
        r.player = r.world().gate;
        r.travel();
        assert!(r.bolts.is_empty());
        r.travel();
        assert!(r.world().guards.len() < 4);
    }
    #[test]
    fn render_islands() {
        let art = art::Art::load().unwrap();
        let mut c = Canvas::new(W, H);
        let mut r = Run::new();
        for _ in 0..2 {
            art.render(&mut c, &r);
            assert_ne!(c.pixels[0], c.pixels[W * H / 2 + W / 2]);
            if let Ok(dir) = std::env::var("POORT_PREVIEW") {
                let mut e = png::Encoder::new(
                    std::fs::File::create(format!("{dir}/{}.png", r.world().name.to_lowercase()))
                        .unwrap(),
                    W as u32,
                    H as u32,
                );
                e.set_color(png::ColorType::Rgb);
                e.write_header()
                    .unwrap()
                    .write_image_data(
                        &c.pixels
                            .iter()
                            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
                            .collect::<Vec<_>>(),
                    )
                    .unwrap();
            }
            r.player = r.world().gate;
            r.travel();
        }
    }
}
