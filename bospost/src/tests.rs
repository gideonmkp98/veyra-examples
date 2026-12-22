use super::*;
fn game() -> GameState {
    let mut game = GameState::new().unwrap();
    game.round.phase = Phase::Running;
    game
}

#[test]
fn routes_visit_every_house_twice() {
    for seed in 0..100 {
        let r = Round::new(seed);
        for i in 0..4 {
            assert_eq!(r.route.iter().filter(|&&n| n == i).count(), 2);
        }
        assert!(r.route.windows(2).all(|p| p[0] != p[1]));
    }
}

#[test]
fn pause_timeout_and_dash() {
    let mut g = game();
    g.round.phase = Phase::Paused;
    g.round.step(1., V::UP, true, &g.village.blocks);
    assert_eq!(g.round.remaining, LIMIT);
    g.round.phase = Phase::Running;
    g.round.position = g.round.enemies()[0];
    g.round.step(0.01, V::RIGHT, true, &g.village.blocks);
    assert_eq!(g.round.hits, 0);
    g.round.dash = 0.;
    g.round.position = g.round.enemies()[0];
    g.round.step(0.02, V::RIGHT, true, &g.village.blocks);
    assert_eq!(g.round.hits, 1);
    g.round.remaining = 0.01;
    g.round.step(0.1, V::ZERO, false, &g.village.blocks);
    assert_eq!(g.round.phase, Phase::Lost);
}

#[test]
fn preview() {
    let mut g = game();
    g.round.step(0.55, V::UP, false, &g.village.blocks);
    assert!(g.round.carrying);
    g.round.step(0.45, V::RIGHT, false, &g.village.blocks);
    let mut frame = Canvas::new(W * 2, H * 2);
    g.draw(&mut frame);
    assert_ne!(frame.pixels[0], frame.pixels[W * 2 * 150 + 400]);
    if std::env::var_os("BOSPOST_PREVIEW").is_some() {
        let file =
            std::fs::File::create(concat!(env!("CARGO_MANIFEST_DIR"), "/bospost.png")).unwrap();
        let mut enc = png::Encoder::new(file, frame.width as u32, frame.height as u32);
        enc.set_color(png::ColorType::Rgb);
        let rgb: Vec<u8> = frame
            .pixels
            .iter()
            .flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8])
            .collect();
        enc.write_header().unwrap().write_image_data(&rgb).unwrap();
    }
}

#[test]
fn full_route_via_roads() {
    let mut g = game();
    for seed in 45..55 {
        g.round = Round::new(seed);
        g.round.phase = Phase::Running;
        for _ in 0..3600 {
            let r = &g.round;
            if r.phase != Phase::Running {
                break;
            }
            let delta = r.goal() - r.position;
            let horizontal = if r.carrying {
                delta.y.abs() < 1.
            } else {
                delta.x.abs() > 1.
            };
            let dir = if horizontal {
                V::RIGHT * delta.x.signum()
            } else {
                V::DOWN * delta.y.signum()
            };
            let dash = horizontal
                && delta.x.abs() > 65.
                && r.enemies()[..r.count()].iter().any(|e| {
                    let d = *e - r.position;
                    (5.0..42.).contains(&d.dot(dir)) && d.y.abs() < 40.
                });
            g.round.step(1. / 60., dir, dash, &g.village.blocks);
        }
        assert_eq!(
            g.round.phase,
            Phase::Won,
            "seed {seed}: {:?}, {} bezorgd, {} treffers",
            g.round.position,
            g.round.delivered,
            g.round.hits
        );
    }
}

#[test]
fn wrong_door_never_delivers() {
    let mut g = game();
    g.round.carrying = true;
    let wrong = (g.round.target().unwrap() + 1) % 4;
    g.round.position = DOORS[wrong];
    g.round.step(0.1, V::ZERO, false, &g.village.blocks);
    assert_eq!(g.round.delivered, 0);
    assert!(g.round.carrying);
}
