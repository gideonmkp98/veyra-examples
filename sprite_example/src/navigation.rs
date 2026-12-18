//! A small navigation grid for the optional firefly trail.
use crate::world::{WORLD_H, WORLD_W, World};
use std::collections::VecDeque;
use veyra::Vec2;
type Point = (f32, f32);
const STEP: usize = 8;
const WIDTH: usize = WORLD_W as usize / STEP;
const HEIGHT: usize = WORLD_H as usize / STEP;
fn point(i: usize) -> Point {
    ((i % WIDTH * STEP) as f32, (i / WIDTH * STEP) as f32)
}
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
    edges: Vec<Vec<usize>>,
}
impl Navigation {
    pub fn new(world: &World) -> Self {
        let mut edges = vec![Vec::new(); WIDTH * HEIGHT];
        for i in 0..edges.len() {
            let a = point(i);
            if !world.can_stand(a.0, a.1) {
                continue;
            }
            for j in [i + 1, i + WIDTH] {
                if j >= edges.len() || (j == i + 1 && j % WIDTH == 0) {
                    continue;
                }
                if clear(world, a, point(j)) {
                    edges[i].push(j);
                    edges[j].push(i);
                }
            }
        }
        Self { edges }
    }
    pub fn route(&self, world: &World, from: Point, targets: &[Point]) -> Vec<Point> {
        if targets.is_empty() {
            return vec![];
        }
        let mut prev = vec![usize::MAX; self.edges.len()];
        let mut queue = VecDeque::new();
        for (i, p) in prev.iter_mut().enumerate() {
            let a = point(i);
            if vec(a).distance_to(vec(from)) <= 12. && clear(world, from, a) {
                *p = i;
                queue.push_back(i);
            }
        }
        while let Some(i) = queue.pop_front() {
            let a = point(i);
            if let Some(&goal) = targets
                .iter()
                .find(|g| vec(**g).distance_to(vec(a)) <= 8. && clear(world, a, **g))
            {
                let mut path = vec![goal];
                let mut node = i;
                loop {
                    path.push(point(node));
                    if prev[node] == node {
                        break;
                    }
                    node = prev[node];
                }
                path.reverse();
                return path;
            }
            for &j in &self.edges[i] {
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
