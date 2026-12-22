//! A small navigation grid for the optional firefly trail.
use crate::world::{WORLD_H, WORLD_W, World};
use std::collections::VecDeque;
use veyra::{Grid, Rect, Vec2};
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
    edges: Grid<Vec<usize>>,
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
                    edges.cells_mut()[i].push(j);
                    edges.cells_mut()[j].push(i);
                }
            }
        }
        Self { edges }
    }
    fn point(&self, i: usize) -> Point {
        let p = self.edges.cell_top_left(i % WIDTH, i / WIDTH);
        (p.x, p.y)
    }
    pub fn route(&self, world: &World, from: Point, targets: &[Point]) -> Vec<Point> {
        if targets.is_empty() {
            return vec![];
        }
        let mut prev = vec![usize::MAX; self.edges.len()];
        let mut queue = VecDeque::new();
        // Only nearby grid nodes can be the first step of a trail.
        let Some(region) = self
            .edges
            .overlapping_region(Rect::centered(vec(from), Vec2::splat(26.)))
        else {
            return vec![];
        };
        for row in region.y..region.y + region.height {
            for col in region.x..region.x + region.width {
                let i = row * WIDTH + col;
                let a = self.point(i);
                if vec(a).distance_to(vec(from)) <= 12. && clear(world, from, a) {
                    prev[i] = i;
                    queue.push_back(i);
                }
            }
        }
        while let Some(i) = queue.pop_front() {
            let a = self.point(i);
            if let Some(&goal) = targets
                .iter()
                .find(|g| vec(**g).distance_to(vec(a)) <= 8. && clear(world, a, **g))
            {
                let mut path = vec![goal];
                let mut node = i;
                loop {
                    path.push(self.point(node));
                    if prev[node] == node {
                        break;
                    }
                    node = prev[node];
                }
                path.reverse();
                return path;
            }
            for &j in &self.edges.cells()[i] {
                if prev[j] == usize::MAX {
                    prev[j] = i;
                    queue.push_back(j);
                }
            }
        }
        vec![]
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
