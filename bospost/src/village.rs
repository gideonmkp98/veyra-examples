use crate::round::{DOORS, HOME, Round};
use veyra::{Animation, AssetStore, Canvas, Color, Rect, Region, Sprite, SpriteDraw, Vec2 as V};

pub const W: usize = 544;
pub const H: usize = 352;
pub struct Village {
    pub store: AssetStore,
    pub mail: Vec<Sprite>,
    actor: Vec<Animation>,
    ground: Canvas,
    props: Vec<SpriteDraw>,
    pub blocks: Vec<Rect>,
}
fn road(x: i32, y: i32) -> bool {
    ((y == 4 || y == 9) && (2..=14).contains(&x))
        || (y == 6 && (5..=11).contains(&x))
        || ((x == 5 || x == 8 || x == 11) && (4..=9).contains(&y))
}

impl Village {
    pub fn load() -> Result<Self, String> {
        let mut store = AssetStore::default();
        macro_rules! atlas {
            ($name:literal,$size:literal,$pivot:expr) => {
                store.load_atlas_bytes(
                    $name,
                    include_bytes!(concat!("../assets/", $name, "/atlas.png")),
                    ($size, $size),
                    $pivot,
                )?
            };
        }
        let paths = atlas!("pad", 32, (0, 0));
        let person = atlas!("bode", 32, (16, 30));
        let mut actor = vec![];
        for row in 0..24 {
            let (count, fps) = [(4, 3.), (8, 9.), (8, 13.)][row / 8];
            actor.push(Animation::new(person.row(&store, row, count)?, fps)?);
        }
        let buildings = atlas!("dorp", 96, (48, 90));
        let mut houses = buildings.row(&store, 0, 4)?;
        houses[2] = atlas!("boshut", 96, (48, 90)).sprite(&store, 0, 0)?;
        let woods = atlas!("bos", 64, (32, 60)).row(&store, 0, 4)?;
        let mail = atlas!("post", 32, (16, 30)).row(&store, 0, 5)?;
        let plaza = atlas!("plein", 32, (16, 30)).row(&store, 0, 4)?;
        let mut ground = Canvas::new(W, H);
        // De vrije grasranden van de MCP-tegels vullen ook de open velden.
        let mut strips = vec![];
        for i in [0, 2, 4, 6, 8, 10, 12, 14] {
            let r = paths.sprite(&store, i % 8, i / 8)?.region;
            strips.push(store.sprite(paths.texture_id(), Region::new(r.x, r.y, 32, 8), (0, 0))?);
        }
        let mut seed = 501_u32;
        for y in 1..11 {
            for x in 0..17 {
                let pos = V::new(x as f32 * 32., y as f32 * 32.);
                if road(x, y) {
                    let mut mask = 0;
                    for (dx, dy, bit) in [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)] {
                        if road(x + dx, y + dy) {
                            mask |= bit;
                        }
                    }
                    ground.draw_sprite(
                        &store,
                        paths.sprite(&store, mask % 8, mask / 8)?,
                        pos,
                        false,
                    );
                } else {
                    for j in 0..4 {
                        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                        ground.draw_sprite(
                            &store,
                            strips[(seed >> 26) as usize % 8],
                            pos + V::new(0., j as f32 * 8.),
                            seed & 1 == 1,
                        );
                    }
                }
            }
        }
        let mut props = Vec::new();
        let mut blocks = Vec::new();
        for (i, p) in DOORS.iter().enumerate() {
            let feet = *p - V::new(0., 16.);
            props.push(SpriteDraw::new(houses[i], feet));
            let w = [42., 40., 55., 76.][i];
            blocks.push(Rect::new(feet.x - w * 0.5, feet.y - 52., w, 52.));
        }
        for i in 0..20 {
            let x = (i * 29) as f32 - 6.;
            props.push(SpriteDraw::new(
                woods[i % 2],
                V::new(x, 65. + (i * 7 % 14) as f32),
            ));
            props.push(SpriteDraw::new(
                woods[(i / 2) % 2],
                V::new(x, 378. + (i * 9 % 14) as f32),
            ));
        }
        for i in 0..8 {
            for x in [9., 535.] {
                props.push(SpriteDraw::new(
                    woods[i % 2],
                    V::new(x, 105. + i as f32 * 32.),
                ));
            }
        }
        for (x, y, k) in [
            (141., 107., 1),
            (185., 91., 0),
            (237., 106., 1),
            (300., 98., 0),
            (362., 105., 1),
            (411., 103., 0),
            (49., 112., 1),
            (495., 123., 1),
            (126., 259., 1),
            (413., 267., 0),
            (49., 257., 0),
            (499., 235., 1),
        ] {
            props.push(SpriteDraw::new(woods[k], V::new(x, y)));
            if y > 160. {
                blocks.push(Rect::new(x - 10., y - 12., 20., 12.));
            }
        }
        for (x, y) in [(215., 190.), (329., 190.), (217., 267.), (327., 267.)] {
            props.push(SpriteDraw::new(plaza[1], V::new(x, y)));
            blocks.push(Rect::new(x - 10., y - 9., 20., 9.));
        }
        for (i, (x, y)) in [
            (49., 161.),
            (123., 131.),
            (146., 181.),
            (200., 120.),
            (248., 126.),
            (350., 123.),
            (425., 144.),
            (492., 159.),
            (140., 291.),
            (224., 238.),
            (309., 254.),
            (394., 295.),
            (292., 111.),
            (138., 235.),
            (423., 194.),
            (51., 293.),
        ]
        .into_iter()
        .enumerate()
        {
            props.push(SpriteDraw::new(
                if i % 3 == 0 { plaza[2] } else { mail[2] },
                V::new(x, y),
            ));
        }
        props.push(SpriteDraw::new(plaza[0], HOME - V::new(0., 8.)));
        Ok(Self {
            store,
            actor,
            ground,
            props,
            blocks,
            mail,
        })
    }

    pub fn draw(&self, c: &mut Canvas, r: &Round) {
        self.ground.present_to(c, Color::BLACK);
        let mut queue = self.props.clone();
        let mut shadow = |p: V, w: f32| {
            c.fill_rect(
                p.x.round() - w,
                p.y.round() - 2.,
                w * 2.,
                4.,
                Color::rgba(23, 28, 42, 87),
            );
        };
        for p in &self.props {
            shadow(p.pos, p.sprite.region.width as f32 * 0.24);
        }
        for (i, p) in r.enemies()[..r.count()].iter().enumerate() {
            let hop = (r.time * 5. + i as f32).sin().abs() * 4.;
            shadow(*p, 11.);
            queue.push(SpriteDraw::new(self.mail[1], *p - V::new(0., hop)).with_depth(p.y));
        }
        shadow(r.position, 9.);
        let action = if r.dash > 0. {
            2
        } else {
            usize::from(r.moving)
        };
        if r.grace == 0. || ((r.grace * 12.) as u32).is_multiple_of(2) {
            queue.push(SpriteDraw::new(
                self.actor[action * 8 + r.facing].sample(r.time),
                r.position,
            ));
        }
        c.draw_sprites_sorted(&self.store, &mut queue, V::ZERO);
        if r.carrying {
            c.draw_sprite(
                &self.store,
                self.mail[0],
                r.position - V::new(0., 28.),
                false,
            );
        }
    }
}
