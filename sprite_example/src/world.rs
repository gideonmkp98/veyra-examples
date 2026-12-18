use crate::{
    catalog::Catalog,
    graphics::{
        assets::Sprite,
        renderer::{Draw, blit},
    },
};
use veyra::{Canvas, Color, Rect, Vec2};
pub const PIER: (f32, f32) = (784., 408.);
pub const COLS: usize = 60;
pub const ROWS: usize = 46;
pub const TILE: usize = 16;
pub const WORLD_W: f32 = (COLS * TILE) as f32;
pub const WORLD_H: f32 = (ROWS * TILE) as f32;
#[derive(Clone, Copy, PartialEq)]
pub enum Ground {
    Grass,
    Path,
    Water,
    Bridge,
    Soil,
}
pub struct Prop {
    pub sprite: Sprite,
    pub x: f32,
    pub y: f32,
}
pub struct World {
    pub tiles: Vec<Ground>,
    pub props: Vec<Prop>,
    pub obstacles: Vec<Rect>,
    pub herbs: Vec<(f32, f32)>,
    pub chest: (f32, f32),
}
impl World {
    pub fn new(c: &Catalog) -> Self {
        let mut w = Self {
            tiles: vec![Ground::Grass; COLS * ROWS],
            props: Vec::new(),
            obstacles: Vec::new(),
            herbs: vec![
                (296., 380.),
                (640., 288.),
                (904., 360.),
                (608., 628.),
                (264., 568.),
                (184., 248.),
            ],
            chest: (496., 368.),
        };
        w.area(29, 8, 3, 32, Ground::Path);
        w.area(9, 24, 44, 3, Ground::Path);
        w.area(12, 13, 3, 13, Ground::Path);
        w.area(22, 21, 16, 7, Ground::Path);
        w.area(25, 18, 3, 6, Ground::Path);
        w.area(34, 17, 3, 8, Ground::Path);
        w.area(39, 29, 17, 3, Ground::Path);
        w.area(39, 25, 3, 7, Ground::Path);
        w.area(16, 33, 15, 3, Ground::Path);
        w.area(42, 14, 14, 15, Ground::Water);
        w.area(42, 21, 14, 2, Ground::Bridge);
        // A short fishing pier branches off the crossing.
        w.area(48, 23, 2, 3, Ground::Bridge);
        w.area(40, 12, 7, 2, Ground::Path);
        w.area(40, 12, 2, 13, Ground::Path);
        w.area(16, 18, 8, 5, Ground::Soil);
        w.area(17, 29, 7, 3, Ground::Soil);
        for (i, (x, y)) in [(416., 320.), (560., 304.), (208., 240.), (736., 192.)]
            .into_iter()
            .enumerate()
        {
            w.prop(c.houses[i % c.houses.len()], x, y);
            w.obstacles.push(Rect {
                x: x - 28.,
                y: y - 39.,
                w: 56.,
                h: 39.,
            });
        }
        // Orchard and forest edges. Tree collisions use trunks, not canopies.
        for row in 0..ROWS {
            for col in 0..COLS {
                let border = !(3..=56).contains(&col) || !(4..=42).contains(&row);
                let grove = (5..11).contains(&col) && (27..38).contains(&row);
                let orchard = (34..40).contains(&col) && (7..15).contains(&row);
                if (border || grove || orchard) && col % 3 == 1 && row % 3 == 1 {
                    w.tree(
                        c,
                        (col * 16 + 8) as f32,
                        (row * 16 + 14) as f32,
                        (col + row) % 3,
                    );
                }
            }
        }
        for (x, y, i) in [
            (336., 208., 1),
            (624., 208., 0),
            (352., 464., 2),
            (656., 560., 1),
            (784., 520., 2),
            (352., 608., 0),
            (832., 192., 1),
        ] {
            w.tree(c, x, y, i);
        }
        // Pen with a visible gap in the top fence.
        for col in 34..44 {
            if col != 38 && col != 39 {
                w.fence(c, 1, col, 33);
            }
            w.fence(c, 9, col, 40);
        }
        for row in 34..40 {
            w.fence(c, 7, 34, row);
            w.fence(c, 7, 43, row);
        }
        for col in 15..24 {
            w.fence(c, 1, col, 17);
        }
        // Repeat only hand-picked decorative cells; never sample atlas padding.
        for i in 0..260 {
            let col = 3 + (i * 37 + 7) % 53;
            let row = 5 + (i * 19 + 3) % 36;
            let x = (col * 16 + 8) as f32;
            let y = (row * 16 + 14) as f32;
            if w.tiles[row * COLS + col] == Ground::Grass && w.walkable(x, y) {
                w.prop(c.decor[2 + i % 3], x, y);
            }
        }
        for (x, y) in [
            (384., 352.),
            (576., 336.),
            (528., 448.),
            (240., 256.),
            (800., 480.),
            (696., 208.),
            (760., 208.),
        ] {
            w.prop(c.objects[1], x, y);
        }
        for row in 18..23 {
            for col in 16..24 {
                w.prop(
                    c.crops[(col - 16) % 3],
                    (col * 16 + 8) as f32,
                    (row * 16 + 14) as f32,
                );
            }
        }
        for row in 29..32 {
            for col in 17..24 {
                w.prop(
                    c.crops[(row - 29) % 3],
                    (col * 16 + 8) as f32,
                    (row * 16 + 14) as f32,
                );
            }
        }
        w
    }
    fn area(&mut self, x: usize, y: usize, w: usize, h: usize, tile: Ground) {
        for row in y..y + h {
            for col in x..x + w {
                self.tiles[row * COLS + col] = tile;
            }
        }
    }
    fn prop(&mut self, sprite: Sprite, x: f32, y: f32) {
        self.props.push(Prop { sprite, x, y });
    }
    fn tree(&mut self, c: &Catalog, x: f32, y: f32, variant: usize) {
        self.prop(c.trees[variant], x, y);
        self.obstacles.push(Rect {
            x: x - 6.,
            y: y - 10.,
            w: 12.,
            h: 12.,
        });
    }
    fn fence(&mut self, c: &Catalog, index: usize, col: usize, row: usize) {
        let (x, y) = ((col * 16 + 8) as f32, (row * 16 + 14) as f32);
        self.prop(c.fences[index], x, y);
        self.obstacles.push(Rect {
            x: x - 8.,
            y: y - 4.,
            w: 16.,
            h: 5.,
        });
    }
    pub fn walkable(&self, x: f32, y: f32) -> bool {
        if x < 48. || y < 64. || x >= WORLD_W - 48. || y >= WORLD_H - 48. {
            return false;
        }
        if self.tiles[y as usize / 16 * COLS + x as usize / 16] == Ground::Water {
            return false;
        }
        !self.obstacles.iter().any(|b| b.contains(Vec2::new(x, y)))
    }
    pub fn can_stand(&self, x: f32, y: f32) -> bool {
        [
            (x - 4., y - 2.),
            (x + 4., y - 2.),
            (x - 4., y + 2.),
            (x + 4., y + 2.),
        ]
        .iter()
        .all(|&(x, y)| self.walkable(x, y))
    }
    pub fn ground(&self, c: &Catalog) -> Canvas {
        let mut out = Canvas::new(COLS * 16, ROWS * 16);
        for row in 0..ROWS {
            for col in 0..COLS {
                let (x, y) = ((col * 16) as i32, (row * 16) as i32);
                let t = self.tiles[row * COLS + col];
                blit(
                    &mut out,
                    &c.store,
                    c.grass[if (col * 13 + row * 7) % 29 == 0 { 1 } else { 0 }],
                    (x, y),
                    false,
                );
                if t == Ground::Path || t == Ground::Water {
                    let same = |dx: isize, dy: isize| {
                        let a = col as isize + dx;
                        let b = row as isize + dy;
                        a >= 0
                            && b >= 0
                            && a < COLS as isize
                            && b < ROWS as isize
                            && (self.tiles[b as usize * COLS + a as usize] == t
                                || (t == Ground::Water
                                    && self.tiles[b as usize * COLS + a as usize]
                                        == Ground::Bridge))
                    };
                    let cx = if !same(-1, 0) {
                        0
                    } else if !same(1, 0) {
                        2
                    } else {
                        1
                    };
                    let cy = if !same(0, -1) {
                        0
                    } else if !same(0, 1) {
                        2
                    } else {
                        1
                    };
                    blit(
                        &mut out,
                        &c.store,
                        if t == Ground::Path {
                            c.paths[cy * 3 + cx]
                        } else {
                            c.water[cy * 3 + cx]
                        },
                        (x, y),
                        false,
                    );
                } else if t == Ground::Soil {
                    out.fill_rect(x as f32, y as f32, 16., 16., Color::hex(0x9B684B));
                    out.fill_rect(x as f32 + 1., y as f32 + 3., 14., 2., Color::hex(0x785440));
                    out.fill_rect(x as f32 + 1., y as f32 + 11., 14., 2., Color::hex(0x785440));
                } else if t == Ground::Bridge {
                    out.fill_rect(x as f32, y as f32, 16., 16., Color::hex(0xA6764D));
                    for n in [0., 5., 10., 15.] {
                        out.fill_rect(x as f32 + n, y as f32, 1., 16., Color::hex(0x70503E));
                    }
                    out.fill_rect(x as f32, y as f32 + 2., 16., 2., Color::hex(0xD5A36C));
                }
            }
        }
        for x in [768., 795.] {
            for y in [369., 389., 409.] {
                out.fill_rect(x, y - 5., 5., 12., Color::hex(0x593f38));
                out.fill_rect(x + 1., y - 4., 3., 9., Color::hex(0x9e6643));
                out.fill_rect(x, y - 5., 5., 3., Color::hex(0xffce80));
            }
        }
        out
    }
    pub fn enqueue(&self, queue: &mut Vec<Draw>, camera: (i32, i32), view: (usize, usize)) {
        for p in &self.props {
            if p.x > camera.0 as f32 - 80.
                && p.x < camera.0 as f32 + view.0 as f32 + 80.
                && p.y > camera.1 as f32 - 32.
                && p.y < camera.1 as f32 + view.1 as f32 + 120.
            {
                queue.push(Draw {
                    sprite: p.sprite,
                    x: p.x,
                    y: p.y,
                    depth: p.y,
                    flip: false,
                });
            }
        }
    }
}
