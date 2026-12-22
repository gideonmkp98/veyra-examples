//! A small navigation grid for the optional firefly trail.
use crate::world::{WORLD_H, WORLD_W, World};
use veyra::{Grid, GridPos, Rect, Vec2, find_nearest_from};
type Point = (f32, f32);
const STEP: usize = 8;
const WIDTH: usize = WORLD_W as usize / STEP;
const HEIGHT: usize = WORLD_H as usize / STEP;
fn vec(p: Point) -> Vec2 {
    Vec2::new(p.0, p.1)
}
fn clear(world: &World, a: Point, b: Point) -> bool {
    let steps = vec(a).distance_to(vec(b)).ceil().max(1.) as usize;
    (1..=steps).all(|n| {
        let t = n as f32 / steps as f32;
        let p = vec(a).lerp(vec(b), t);
        world.can_stand(p.x, p.y)
    })
}
pub struct Navigation {
    edges: Grid<Vec<GridPos>>,
}
impl Navigation {
    pub fn new(world: &World) -> Self {
        let mut edges = Grid::from_fn(WIDTH, HEIGHT, STEP as f32, |_, _| Vec::new());
        for i in 0..edges.len() {
            let (col, row) = (i % WIDTH, i / WIDTH);
            let a = edges.cell_top_left(col, row);
            if !world.can_stand(a.x, a.y) {
                continue;
            }
            for (x, y) in edges.neighbors_4(col, row) {
                let j = y * WIDTH + x;
                if j <= i {
                    continue;
                }
                let b = edges.cell_top_left(x, y);
                if clear(world, (a.x, a.y), (b.x, b.y)) {
                    edges.cells_mut()[i].push((x, y));
                    edges.cells_mut()[j].push((col, row));
                }
            }
        }
        Self { edges }
    }
    fn point(&self, (col, row): GridPos) -> Point {
        let p = self.edges.cell_top_left(col, row);
        (p.x, p.y)
    }
    pub fn route(&self, world: &World, from: Point, targets: &[Point]) -> Vec<Point> {
        if targets.is_empty() {
            return vec![];
        }
        let mut starts = Vec::new();
        // Only nearby grid nodes can be the first step of a trail.
        let Some(region) = self
            .edges
            .overlapping_region(Rect::centered(vec(from), Vec2::splat(26.)))
        else {
            return vec![];
        };
        for row in region.y..region.y + region.height {
            for col in region.x..region.x + region.width {
                let a = self.point((col, row));
                if vec(a).distance_to(vec(from)) <= 12. && clear(world, from, a) {
                    starts.push((col, row));
                }
            }
        }
        let mut goal = None;
        let Some(path) = find_nearest_from(
            &self.edges,
            starts,
            |(x, y), to| {
                self.edges
                    .get(x, y)
                    .is_some_and(|edges| edges.contains(&to))
            },
            |pos| {
                let a = self.point(pos);
                goal = targets
                    .iter()
                    .copied()
                    .find(|&g| vec(g).distance_to(vec(a)) <= STEP as f32 && clear(world, a, g));
                goal.is_some()
            },
        ) else {
            return vec![];
        };
        path.cells
            .into_iter()
            .map(|pos| self.point(pos))
            .chain(goal)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::Catalog, game::State};
    #[test]
    fn trail_reaches_each_herb_then_the_chest() {
        let c = Catalog::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"))
            .unwrap();
        let world = World::new(&c);
        let nav = Navigation::new(&world);
        let s = State::new(world.herbs.len());
        let mut start = (s.x, s.y);
        assert!(nav.route(&world, start, &[]).is_empty());
        let outside = (-50., -50.);
        assert!(nav.route(&world, start, &[outside]).is_empty());
        assert_eq!(
            nav.route(&world, start, &[outside, world.chest]).last(),
            Some(&world.chest)
        );
        for &goal in world.herbs.iter().chain(std::iter::once(&world.chest)) {
            let path = nav.route(&world, start, &[goal]);
            assert_eq!(path.last(), Some(&goal), "from {start:?}");
            for next in path {
                assert!(clear(&world, start, next));
                start = next;
            }
        }
    }
}
