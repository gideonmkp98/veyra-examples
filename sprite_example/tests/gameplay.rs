use sprite_example::{
    catalog::Catalog,
    game::{Controls, State},
    world::{WORLD_H, WORLD_W, World},
};
use std::{collections::VecDeque, path::Path};
fn setup() -> (Catalog, World) {
    let c = Catalog::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap();
    let w = World::new(&c);
    (c, w)
}
#[test]
fn every_quest_target_is_reachable_from_spawn() {
    let (_, w) = setup();
    let state = State::new(w.herbs.len());
    let cols = (WORLD_W / 8.) as usize;
    let rows = (WORLD_H / 8.) as usize;
    let mut seen = vec![false; cols * rows];
    let start = (state.x as usize / 8, state.y as usize / 8);
    let mut queue = VecDeque::from([start]);
    seen[start.1 * cols + start.0] = true;
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x as isize + dx, y as isize + dy);
            if nx < 0 || ny < 0 || nx >= cols as isize || ny >= rows as isize {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            let i = ny * cols + nx;
            if !seen[i]
                && w.can_stand(nx as f32 * 8., ny as f32 * 8.)
                && w.can_stand(
                    x as f32 * 8. + dx as f32 * 4.,
                    y as f32 * 8. + dy as f32 * 4.,
                )
            {
                seen[i] = true;
                queue.push_back((nx, ny));
            }
        }
    }
    for &(tx, ty) in w.herbs.iter().chain(std::iter::once(&w.chest)) {
        assert!(
            seen.iter().enumerate().any(|(i, &reachable)| reachable
                && ((i % cols) as f32 * 8. - tx).hypot((i / cols) as f32 * 8. - ty) < 24.),
            "Unreachable quest target {tx},{ty}"
        );
    }
}
#[test]
fn collect_then_deliver_and_pause() {
    let (_, w) = setup();
    let mut s = State::new(w.herbs.len());
    s.x = w.chest.0;
    s.y = w.chest.1;
    s.tick(
        0.,
        Controls {
            interact: true,
            ..Default::default()
        },
        &w,
    );
    assert!(!s.complete);
    for &(x, y) in &w.herbs {
        s.x = x;
        s.y = y;
        s.tick(
            0.,
            Controls {
                interact: true,
                ..Default::default()
            },
            &w,
        );
    }
    assert_eq!(s.count(), 6);
    s.tick(
        0.,
        Controls {
            interact: true,
            ..Default::default()
        },
        &w,
    );
    assert_eq!(s.count(), 6);
    s.x = w.chest.0;
    s.y = w.chest.1;
    s.tick(
        0.,
        Controls {
            interact: true,
            ..Default::default()
        },
        &w,
    );
    assert!(s.complete);
    s.tick(
        0.,
        Controls {
            pause: true,
            ..Default::default()
        },
        &w,
    );
    let x = s.x;
    let time = s.time;
    s.tick(
        0.1,
        Controls {
            x: 1.,
            ..Default::default()
        },
        &w,
    );
    assert_eq!(s.x, x);
    assert_eq!(s.time, time);
}
#[test]
fn all_decorative_regions_contain_visible_pixels() {
    let (c, _) = setup();
    for sprite in c
        .crops
        .iter()
        .chain(&c.trees)
        .chain(&c.houses)
        .chain(c.chest.frames())
    {
        let tex = c.store.texture(sprite.texture).unwrap();
        let r = sprite.region;
        assert!(
            (r.y..r.y + r.height)
                .any(|y| (r.x..r.x + r.width).any(|x| tex.pixels[y * tex.width + x] >> 24 > 0)),
            "Empty sprite region {r:?}"
        );
    }
}
#[test]
fn water_blocks_but_bridge_allows_crossing() {
    let (_, w) = setup();
    assert!(!w.can_stand(736., 304.));
    assert!(w.can_stand(736., 352.));
}

#[test]
fn settings_freeze_and_do_not_trigger_interactions() {
    let (_, w) = setup();
    let mut s = State::new(w.herbs.len());
    (s.x, s.y) = w.herbs[0];
    s.tick(
        0.1,
        Controls {
            settings: true,
            ..Default::default()
        },
        &w,
    );
    s.tick(
        0.1,
        Controls {
            toggle: true,
            interact: true,
            x: 1.,
            ..Default::default()
        },
        &w,
    );
    assert!(!s.show_fps);
    assert_eq!(s.count(), 0);
    assert_eq!(s.time, 0.);
    assert_eq!((s.x, s.y), w.herbs[0]);
    s.tick(
        0.1,
        Controls {
            settings: true,
            ..Default::default()
        },
        &w,
    );
    assert_eq!(s.menu, None);
}
#[test]
fn herbs_stay_clear_of_crop_beds_and_solid_tiles() {
    let (_, w) = setup();
    for &(x, y) in &w.herbs {
        assert!(w.can_stand(x, y), "blocked herb {x} {y}");
        assert!(
            w.tiles.get_at_world(veyra::Vec2::new(x, y))
                != Some(&sprite_example::world::Ground::Soil)
        );
    }
}

#[test]
fn fast_motion_slides_along_water_and_crosses_the_bridge() {
    use veyra::Vec2;
    let (_, w) = setup();
    let bank = w.move_player(Vec2::new(656., 300.), Vec2::new(160., 12.));
    assert!(bank.hit_x && !bank.hit_y);
    assert!((bank.center().x - 668.).abs() < 0.01);
    assert_eq!(bank.center().y, 312.);
    assert!(w.can_stand(bank.center().x, bank.center().y));
    let crossing = w.move_player(Vec2::new(656., 352.), Vec2::new(244., 0.));
    assert!(!crossing.collided());
    assert_eq!(crossing.center(), Vec2::new(900., 352.));
    let fence = w.move_player(Vec2::new(280., 264.), Vec2::new(0., 80.));
    assert!(fence.hit_y && fence.center().y <= 280.);
}

#[test]
fn pond_animates_without_painting_over_bridge() {
    use veyra::{Camera2D, Canvas, Vec2};
    let (catalog, mut w) = setup();
    let camera = Camera2D::from_size(224, 240).with_center(Vec2::new(784., 344.));
    let mut before = Canvas::new(224, 240);
    let mut after = Canvas::new(224, 240);
    w.draw_water(&mut before, &catalog, &camera);
    w.update(0.5);
    w.draw_water(&mut after, &catalog, &camera);
    assert!(before.pixels != after.pixels);
    for frame in [before, after] {
        assert!(frame.pixels[112 * 224..144 * 224].iter().all(|&p| p == 0));
    }
}
