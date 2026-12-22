use super::*;
use sprite_example::{badge, text};
use std::collections::HashMap;
use veyra::{AssetStore, Atlas, Color, Region, Sprite};
const CREAM: Color = Color::hex(0xfff1cf);
const GOLD: Color = Color::hex(0xffda65);
pub struct Art {
    store: AssetStore,
    sheets: HashMap<&'static str, Vec<Sprite>>,
    land: [Canvas; 2],
}
fn dot(c: &mut Canvas, p: Vec2, size: f32, color: Color) {
    c.fill_rect(p.x - size / 2., p.y - size / 2., size, size, color);
}
fn label(c: &mut Canvas, s: &str, p: Vec2, color: Color) {
    let x = p.x - s.len() as f32 * 6.;
    badge(c, x - 12., p.y - 9., s.len() as f32 * 12. + 24., 32.);
    text(c, s, x, p.y, 2., color);
}
impl Art {
    pub fn load() -> Result<Self, String> {
        let mut store = AssetStore::new(concat!(env!("CARGO_MANIFEST_DIR"), "/assets"));
        let mut sheets = HashMap::new();
        for (name, count, y) in [
            ("tree", 8, 190),
            ("bush", 8, 74),
            ("wave", 16, 32),
            ("rock", 1, 32),
            ("castle", 1, 202),
            ("tower", 1, 210),
            ("gold", 1, 64),
            ("idle", 8, 121),
            ("run", 6, 121),
            ("guard", 8, 121),
            ("chase", 6, 121),
            ("pulse", 1, 16),
            ("spark", 8, 96),
            ("foam", 16, 96),
        ] {
            let id = store.load(format!("{name}.png"))?;
            let t = store
                .texture(id)
                .ok_or_else(|| format!("Ontbrekende texture voor {name}"))?;
            let width = t.width / count;
            let atlas = Atlas::new(&store, id, (width, t.height), ((width / 2) as i32, y))?;
            sheets.insert(name, atlas.row(&store, 0, count)?);
        }
        let mut land = std::array::from_fn(|_| Canvas::new(W, H));
        for (i, name) in ["grass", "mist"].iter().enumerate() {
            let id = store.load(format!("{name}.png"))?;
            let c = &mut land[i];
            c.clear(Color::hex([0x46b8c2, 0x325576][i]));
            for y in 0..9 {
                for x in 0..16 {
                    let edge = |n, last| {
                        if n == 0 {
                            0
                        } else if n == last {
                            2
                        } else {
                            1
                        }
                    };
                    let tile = store.sprite(
                        id,
                        Region::new(edge(x, 15) * 64, edge(y, 8) * 64, 64, 64),
                        (0, 0),
                    )?;
                    c.draw_sprite(
                        &store,
                        tile,
                        Vec2::new(64. + x as f32 * 64., 96. + y as f32 * 64.),
                        false,
                    );
                }
            }
        }
        Ok(Self {
            store,
            sheets,
            land,
        })
    }
    pub fn render(&self, c: &mut Canvas, r: &Run) {
        let w = r.world();
        let tick = (r.time * 10.) as usize;
        let sprite = |c: &mut Canvas, name: &str, p: Vec2, frame: usize, flip: bool| {
            let row = &self.sheets[name];
            c.draw_sprite(&self.store, row[frame % row.len()], p, flip);
        };
        c.pixels.copy_from_slice(&self.land[r.active].pixels);
        for i in 0..16 {
            for y in [128., 640.] {
                sprite(c, "foam", V(96. + 64. * i as f32, y), tick + i, false);
            }
        }
        for i in 1..8 {
            for x in [96., 1056.] {
                sprite(c, "foam", V(x, 128. + 64. * i as f32), tick + i, false);
            }
        }
        for y in 96..672 {
            let row = y * W + 64..y * W + 1088;
            c.pixels[row.clone()].copy_from_slice(&self.land[r.active].pixels[row]);
        }
        for (i, x) in [34., 346., 762., 1117.].into_iter().enumerate() {
            sprite(
                c,
                "wave",
                V(x, [298., 704., 64., 521.][i]),
                tick + i * 4,
                false,
            );
        }
        for i in 0..105 {
            let p = V(
                108. + ((i * 379) % 936) as f32,
                156. + ((i * 131) % 450) as f32,
            );
            dot(c, p, 4., Color::hex([0xc3dd75, 0x8bc4af][r.active]));
            dot(c, p + V(6., -3.), 3., Color::hex(0xffefb5));
        }
        for (i, &(p, size)) in w.blocks.iter().enumerate() {
            let name = if size > 80. {
                "castle"
            } else if size > 50. {
                "tower"
            } else {
                "tree"
            };
            sprite(c, name, p, tick + i, false);
            sprite(c, "bush", p + V(size * 0.9, 14.), tick + i, false);
            sprite(c, "rock", p + V(-size, 12.), 0, false);
        }
        for (i, x) in [107., 390., 692., 995.].into_iter().enumerate() {
            sprite(
                c,
                "bush",
                V(
                    x,
                    if (i + r.active).is_multiple_of(2) {
                        140.
                    } else {
                        648.
                    },
                ),
                tick + i,
                false,
            );
        }
        let gate = w.gate - V(0., 42.);
        for i in 0..52 {
            let a = i as f32 * 0.121 + r.time;
            let p = gate + V(a.cos() * 33., a.sin() * 47.);
            dot(c, p, 12., Color::hex(0x364776));
            dot(
                c,
                p,
                7.,
                if i % 3 == 0 {
                    CREAM
                } else {
                    Color::hex(0x73ffff)
                },
            );
            dot(
                c,
                gate + V(a.sin() * 21., (a * 2.).cos() * 30.),
                4.,
                Color::hex(0x9dfaff),
            );
        }
        label(
            c,
            &format!("E / {}", r.worlds[1 - r.active].name),
            gate - V(0., 83.),
            if r.near_gate() { GOLD } else { CREAM },
        );
        for &p in &w.gold {
            let pos = p + V(0., (r.time * 4. + p.x).sin() * 5.);
            for i in 0..10 {
                let a = r.time * 2. + i as f32 * 0.628;
                dot(c, pos + V(a.cos(), a.sin()) * 30., 4., GOLD);
            }
            sprite(c, "gold", pos, 0, false);
        }
        for g in &w.guards {
            sprite(
                c,
                if g.awake { "chase" } else { "guard" },
                g.pos,
                tick,
                g.pos.x > r.player.x,
            );
            for i in 0..g.hp {
                dot(
                    c,
                    g.pos + V(i as f32 * 10. - 5., -66.),
                    7.,
                    Color::hex(0xb83545),
                );
            }
        }
        let p = r.player;
        if r.shield <= 0. || tick.is_multiple_of(2) {
            sprite(c, if r.moving { "run" } else { "idle" }, p, tick, r.left);
            sprite(
                c,
                "pulse",
                p + V(if r.left { -37. } else { 37. }, -19.),
                0,
                r.left,
            );
        }
        for i in 0..3 {
            c.fill_rect(
                p.x - 9. + i as f32 * 3.,
                p.y - 76. + i as f32 * 4.,
                18. - i as f32 * 6.,
                4.,
                CREAM,
            );
        }
        for b in &r.bolts {
            let p = b.p - V(0., 18.);
            dot(c, p - b.velocity * 0.018, 7., GOLD);
            dot(c, p, 12., Color::hex(0x39cced));
            dot(c, p, 7., CREAM);
        }
        for &(p, age) in &r.sparks {
            sprite(c, "spark", p, (age * 20.) as usize, false);
        }
        badge(c, 22., 18., 1108., 52.);
        text(c, w.name, 45., 33., 3., CREAM);
        text(
            c,
            &format!("HIER  {}/3     GOUD  {}/6", 3 - w.gold.len(), r.total()),
            398.,
            37.,
            2.,
            GOLD,
        );
        text(c, "LEVEN", 905., 37., 2., CREAM);
        for i in 0..5 {
            c.fill_rect(
                980. + i as f32 * 25.,
                34.,
                18.,
                20.,
                Color::hex(if i < r.hp { 0xff7965 } else { 0x203337 }),
            );
        }
        let hint = if r.near_gate() {
            "E / REIS DOOR DE POORT"
        } else if r.total() == 6 && r.active == 0 {
            "BRENG HET GOUD NAAR DE KASTEELDEUR"
        } else if w.gold.is_empty() {
            "GA NAAR DE POORT EN DRUK OP E"
        } else {
            "PAK HET GOUD OP BEIDE EILANDEN"
        };
        label(c, hint, V(576., 685.), GOLD);
        label(
            c,
            "WASD / LOPEN    SPATIE / AUTOMATISCH    KLIK / RICHT EN VUUR    P / PAUZE",
            V(576., 728.),
            CREAM,
        );
        if r.won || r.hp == 0 || r.paused {
            badge(c, 300., 299., 552., 158.);
            let (title, action) = if r.won {
                ("GOUD VEILIG", "R / OPNIEUW")
            } else if r.hp == 0 {
                ("VERSLAGEN", "R / OPNIEUW")
            } else {
                ("PAUZE", "P / VERDER")
            };
            text(c, title, 576. - title.len() as f32 * 15., 334., 5., GOLD);
            label(c, action, V(576., 405.), CREAM);
        }
    }
}
