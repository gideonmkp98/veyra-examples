use super::*;
fn game() -> Office {
    let mut app = Office::new(Save::default());
    app.protected = true;
    app
}
fn click(a: &mut Office, b: Action) {
    a.paint();
    let area = a.ui_for_test(b);
    a.ui.mouse = Some(area);
    assert!(a.ui.hit() == Some(b));
    a.act(b);
    a.save_error = false;
    a.paint()
}
#[test]
fn pc_to_console() {
    let mut a = game();
    for b in [
        Start,
        Work,
        Demo,
        Go(Map),
        Go(Place(1)),
        Test(0),
        Home,
        Work,
        Work,
        Go(Launch),
        Publish,
    ] {
        click(&mut a, b)
    }
    assert_eq!(a.save.studio.archive.len(), 1);
    let saved = serde_json::to_vec(&a.save).unwrap();
    a.save = serde_json::from_slice(&saved).unwrap();
    for b in [
        Go(Place(2)),
        Buy(0),
        Go(Archive),
        Port,
        Work,
        Work,
        Work,
        Work,
        Go(Launch),
        Publish,
        Patch,
        Prev,
        Next,
        Home,
    ] {
        click(&mut a, b)
    }
    let s = &a.save.studio;
    assert_eq!(s.archive.len(), 2);
    assert_eq!(s.archive[0].build.id, s.archive[1].build.id);
    assert!(s.archive[1].patched && s.archive[1].sold > 0 && s.deadline.is_none());
    assert_eq!(
        s.cash,
        450 + s.fees - s.costs + s.archive.iter().map(|r| r.income).sum::<i32>()
    );
}
#[test]
fn solo_and_club() {
    let mut a = game();
    for b in [
        Start,
        Work,
        Go(Map),
        Go(Place(3)),
        Test(2),
        Home,
        Cut,
        Work,
        Go(Launch),
        Channel,
        Publish,
    ] {
        click(&mut a, b)
    }
    assert_eq!(a.save.studio.archive[0].channel, 1);
    let mut a = game();
    for b in [Start, Work, Work, Work, Go(Launch), Publish] {
        click(&mut a, b)
    }
    assert_eq!(a.save.studio.archive[0].build.system, 0)
}
#[test]
fn test_save_and_deadline() {
    let mut s = Studio::default();
    s.start(Build::default());
    s.plan([2, 1, 1, 1, 0]);
    s.visit(0);
    let mut s: Studio = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
    assert!(s.current.as_ref().unwrap().tested[0]);
    s.publish(12, 0);
    assert!(s.archive.is_empty());
    s.plan([2, 1, 1, 1, 0]);
    s.plan([2, 1, 1, 1, 0]);
    s.publish(12, 0);
    assert!(s.deadline.is_some());
    for _ in 0..9 {
        s.job()
    }
    assert!(s.deadline.is_none())
}
#[test]
#[ignore]
fn preview() {
    let mut a = game();
    for (i, p) in [Dev, Map, Place(1), Place(2), Place(3), Ledger, Dev, Archive]
        .into_iter()
        .enumerate()
    {
        if i == 6 {
            a.act(Start);
            a.act(Work)
        }
        if i == 7 {
            a.act(Work);
            a.act(Work);
            a.act(Publish)
        }
        a.page = p;
        a.save_error = false;
        let mut c = Canvas::new(W * 2, H * 2);
        a.draw(&mut c);
        let file = std::fs::File::create(format!("../../target/pixel-office-{i}.png")).unwrap();
        let mut enc = png::Encoder::new(file, c.width as u32, c.height as u32);
        enc.set_color(png::ColorType::Rgb);
        let bytes: Vec<_> = c
            .pixels
            .iter()
            .flat_map(|p| [*p >> 16, *p >> 8, *p].map(|v| v as u8))
            .collect();
        enc.write_header()
            .unwrap()
            .write_image_data(&bytes)
            .unwrap()
    }
}

#[test]
fn prototypes() {
    for (genre, moves) in [(0, vec![0; 8]), (1, vec![0, 8]), (2, vec![1, 0, 1])] {
        let mut a = game();
        a.save.draft.genre = genre;
        for action in [Start, Work, Go(Play(false))] {
            click(&mut a, action)
        }
        for i in moves {
            click(&mut a, Tap(i))
        }
        assert!(a.round.won);
        assert_eq!(a.save.studio.current.unwrap().work[3], 2)
    }
}

#[test]
fn resume_week() {
    let mut a = game();
    for action in [Start, Work, Point(0, -1), Point(3, 1)] {
        click(&mut a, action)
    }
    let path = std::env::temp_dir().join(format!("pixel-office-test-{}.json", std::process::id()));
    a.save.store(&path).unwrap();
    a.act(Work);
    a.save.store(&path).unwrap();
    let resumed = Office::new(Save::load(&path).unwrap());
    std::fs::remove_file(path).unwrap();
    assert_eq!(resumed.plan, [1, 1, 1, 2, 0]);
    assert_eq!(resumed.save.studio.week, 2);
    assert_eq!(resumed.save.studio.current.unwrap().work, [3, 2, 2, 3, 0])
}
