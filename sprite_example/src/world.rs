use crate::catalog::Catalog;
use veyra::{
    Camera2D, Canvas, Color, Grid, MoveResult, Rect, Sprite, SpriteDraw, Tile, Tilemap, Vec2,
    autotile_9slice, is_grid_rect_free, is_rect_free, move_and_slide_grid,
};
pub const PIER: (f32, f32) = (784., 408.);
pub const COLS: usize = 60;
pub const ROWS: usize = 46;
pub const TILE: usize = 16;
pub const WORLD_W: f32 = (COLS * TILE) as f32;
pub const WORLD_H: f32 = (ROWS * TILE) as f32;
const WALK_BOUNDS: Rect = Rect::new(48., 64., WORLD_W - 96., WORLD_H - 112.);
pub(crate) fn feet(at: Vec2) -> Rect {
    Rect::centered(at, Vec2::new(8., 4.))
}
#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub(crate) mining_duration: f32,
    pub tiles: Grid<Ground>,
    map: Tilemap,
    vegetation: usize,
    ripples: usize,
    pub props: Vec<Prop>,
    pub obstacles: Vec<Rect>,
    pub herbs: Vec<(f32, f32)>,
    pub chest: (f32, f32),
}
impl World {
    pub fn new(c: &Catalog) -> Self {
        let mut map = Tilemap::new(COLS, ROWS, TILE as f32);
        let vegetation = map.add_named_layer("vegetation");
        map.layer_mut(vegetation).unwrap().offset = Vec2::new(8., 14.);
        let ripples = map.add_named_layer("ripples");
        let mut w = Self {
            mining_duration: c.mining[0].duration(),
            tiles: Grid::new(COLS, ROWS, TILE as f32, Ground::Grass),
            map,
            vegetation,
            ripples,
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
        w.tiles.fill_region(29, 8, 3, 32, Ground::Path);
        w.tiles.fill_region(9, 24, 44, 3, Ground::Path);
        w.tiles.fill_region(12, 13, 3, 13, Ground::Path);
        w.tiles.fill_region(22, 21, 16, 7, Ground::Path);
        w.tiles.fill_region(25, 18, 3, 6, Ground::Path);
        w.tiles.fill_region(34, 17, 3, 8, Ground::Path);
        w.tiles.fill_region(39, 29, 17, 3, Ground::Path);
        w.tiles.fill_region(39, 25, 3, 7, Ground::Path);
        w.tiles.fill_region(16, 33, 15, 3, Ground::Path);
        w.tiles.fill_region(42, 14, 14, 15, Ground::Water);
        w.tiles.fill_region(42, 21, 14, 2, Ground::Bridge);
        // A short fishing pier branches off the crossing.
        w.tiles.fill_region(48, 23, 2, 3, Ground::Bridge);
        w.tiles.fill_region(40, 12, 7, 2, Ground::Path);
        w.tiles.fill_region(40, 12, 2, 13, Ground::Path);
        w.tiles.fill_region(16, 18, 8, 5, Ground::Soil);
        w.tiles.fill_region(
            crate::farm::COL,
            crate::farm::ROW,
            crate::farm::WIDTH,
            crate::farm::HEIGHT,
            Ground::Soil,
        );
        w.obstacles.push(crate::farm::counter());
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
            (352., 448., 2),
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
            if w.tiles.get(col, row) == Some(&Ground::Grass) && w.walkable(x, y) {
                w.map.put_tile(vegetation, col, row, c.decor[2 + i % 3]);
            }
        }
        for (x, y) in [
            (384., 352.),
            (608., 336.),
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
                w.map
                    .put_tile(vegetation, col, row, c.crops[(col - 16) % 3]);
            }
        }
        let glint = w.map.add_animation(c.glint.clone());
        for (col, row, tile) in w.tiles.iter_cells() {
            if *tile == Ground::Water && (col * 13 + row * 7) % 5 == 0 {
                let phase = ((col * 7 + row * 3) % 17) as f32 * 0.17;
                w.map
                    .put_tile(ripples, col, row, Tile::animated_with_phase(glint, phase));
            }
        }
        w
    }
    pub fn update(&mut self, dt: f32) {
        self.map.update(dt);
    }
    pub fn draw_water(&self, frame: &mut Canvas, c: &Catalog, camera: &Camera2D) {
        self.map
            .draw_layer_with_camera(self.ripples, frame, &c.store, camera);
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
        let at = Vec2::new(x, y);
        WALK_BOUNDS.contains(at)
            && self.tiles.get_at_world(at) != Some(&Ground::Water)
            && !self.obstacles.iter().any(|b| b.contains(at))
    }
    pub fn can_stand(&self, x: f32, y: f32) -> bool {
        let hitbox = feet(Vec2::new(x, y));
        is_rect_free(hitbox, &self.obstacles, Some(WALK_BOUNDS))
            && is_grid_rect_free(hitbox, &self.tiles, |t| *t == Ground::Water)
    }
    pub fn move_player(&self, from: Vec2, delta: Vec2) -> MoveResult {
        move_and_slide_grid(
            feet(from),
            delta,
            &self.obstacles,
            &self.tiles,
            |t| *t == Ground::Water,
            Some(WALK_BOUNDS),
        )
    }

    pub fn ground(&self, c: &Catalog) -> Canvas {
        // Bake static layers once so sprite benchmarks keep a fixed background.
        let mut base = Tilemap::new(COLS, ROWS, TILE as f32);
        let grass = base.add_named_layer("grass");
        let surface = base.add_named_layer("paths and water");
        base.layer_mut(grass)
            .unwrap()
            .rebuild_from(&self.tiles, |col, row, _| {
                let variant = usize::from((col * 13 + row * 7) % 29 == 0);
                Some(Tile::new(c.grass[variant]))
            });
        base.layer_mut(surface)
            .unwrap()
            .rebuild_from(&self.tiles, |col, row, t| {
                let sheet = match t {
                    Ground::Path => &c.paths,
                    Ground::Water => &c.water,
                    _ => return None,
                };
                let index = autotile_9slice(&self.tiles, col, row, |neighbor| {
                    neighbor == t || (*t == Ground::Water && *neighbor == Ground::Bridge)
                });
                Some(Tile::new(sheet[index]))
            });
        let mut out = Canvas::new(COLS * TILE, ROWS * TILE);
        base.draw(&mut out, &c.store, Vec2::ZERO);
        for (col, row, &t) in self.tiles.iter_cells() {
            let Vec2 { x, y } = self.tiles.cell_top_left(col, row);
            if t == Ground::Soil {
                out.fill_rect(x, y, 16., 16., Color::hex(0x9B684B));
                out.fill_rect(x + 1., y + 3., 14., 2., Color::hex(0x785440));
                out.fill_rect(x + 1., y + 11., 14., 2., Color::hex(0x785440));
            } else if t == Ground::Bridge {
                out.fill_rect(x, y, 16., 16., Color::hex(0xA6764D));
                for n in [0., 5., 10., 15.] {
                    out.fill_rect(x + n, y, 1., 16., Color::hex(0x70503E));
                }
                out.fill_rect(x, y + 2., 16., 2., Color::hex(0xD5A36C));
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
    pub fn enqueue(&self, queue: &mut Vec<SpriteDraw>, camera: &Camera2D) {
        let view = camera.visible_rect();
        for p in &self.props {
            let (px, py) = p.sprite.pivot;
            let r = p.sprite.region;
            let bounds = Rect::new(
                p.x - px as f32,
                p.y - py as f32,
                r.width as f32,
                r.height as f32,
            );
            if view.intersects(bounds) {
                queue.push(SpriteDraw::new(p.sprite, Vec2::new(p.x, p.y)));
            }
        }
        // Tile depth uses the cell center. These pivots are at the plant's feet.
        self.map
            .enqueue_layer_sorted(self.vegetation, queue, camera, -8.);
    }
}
