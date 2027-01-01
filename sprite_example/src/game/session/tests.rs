use super::*;
use std::fs;

fn with_game(test: impl FnOnce(&mut Clover, &Path)) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("clover-profile-{}-{id}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let village = Village::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap();
    let mut game = Clover::new(village, Preferences::default(), root.clone());
    test(&mut game, &root);
    drop(game);
    fs::remove_dir_all(root).unwrap();
}

fn start(game: &mut Clover) {
    let s = &mut game.scenes.shared_mut().game.state;
    s.started = true;
    s.title = None;
    game.scenes.replace(Screen::new(Page::World));
}

#[test]
fn profile_survives_moving_the_installation() {
    fn copy_assets(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).unwrap();
        for item in fs::read_dir(src).unwrap() {
            let item = item.unwrap();
            let target = dst.join(item.file_name());
            if item.file_type().unwrap().is_dir() {
                copy_assets(&item.path(), &target);
            } else if item.file_type().unwrap().is_file() {
                fs::copy(item.path(), target).unwrap();
            }
        }
    }

    with_game(|_, sandbox| {
        let profile = sandbox.join("profile");
        let install = sandbox.join("Clover Crossing");
        let moved = sandbox.join("Nieuw dorp");
        let assets = Path::new("assets/sprites");
        copy_assets(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"),
            &install.join(assets),
        );
        {
            let village = Village::load(&install.join(assets)).unwrap();
            let mut first = Clover::new(village, Preferences::default(), profile.clone());
            start(&mut first);
            let session = first.scenes.shared_mut();
            session.game.state.names.farm = "Meidoorn".into();
            session.game.state.gathered[0] = true;
            session.prefs.options.music_volume = 0.25;
            session.changed();
            assert!(session.save(1));
        }
        assert_eq!(fs::read_dir(&install).unwrap().count(), 1);
        fs::rename(&install, &moved).unwrap();
        let mut village = Village::load(&moved.join(assets)).unwrap();
        let prefs = Preferences::load(&profile).unwrap();
        assert_eq!(prefs.options.music_volume, 0.25);
        prefs.apply(&mut village);
        let mut second = Clover::new(village, prefs, profile);
        let session = second.scenes.shared_mut();
        for slot in [0, 1] {
            assert!(session.load(slot));
            assert_eq!(session.game.state.names.farm, "Meidoorn");
            assert!(session.game.state.gathered[0]);
        }
    });
}

#[test]
fn separate_slots_restore_farm_clock_and_progress_without_partial_loads() {
    with_game(|game, root| {
        start(game);
        let session = game.scenes.shared_mut();
        let s = &mut session.game.state;
        s.clock.set_speed(4.);
        s.calendar.set_time(3, 23, 59).unwrap();
        s.gathered[0] = true;
        s.mined[1] = true;
        s.names.player = "Jo".into();
        s.names.farm = "Maple Hill".into();
        s.caught = 4;
        s.farm.fish = 3;
        let pos = Vec2::new(280., 472.);
        s.farm.interact(pos);
        s.farm.interact(pos);
        s.farm.grow(6.);
        assert!(session.save(1));
        session.game.state.names = Names::default();
        session.game.state.caught = 5;
        assert!(session.save(2));
        assert!(session.load(1));
        let s = &mut session.game.state;
        assert_eq!((s.caught, s.farm.fish), (4, 3));
        assert_eq!((&*s.names.player, &*s.names.farm), ("Jo", "Maple Hill"));
        assert!(s.gathered[0] && s.mined[1]);
        assert_eq!(s.clock.speed(), 4.);
        assert_eq!(
            (s.calendar.day(), s.calendar.hour(), s.calendar.minute()),
            (3, 23, 59)
        );
        assert_eq!(s.farm.hint(pos), Some("GROWING"));
        s.farm.grow(6.);
        assert_eq!(s.farm.hint(pos), Some("E / HARVEST"));
        assert!(session.load(2));
        fs::write(root.join("slot-3.json"), "{").unwrap();
        assert!(!session.load(3));
        assert_eq!(session.game.state.caught, 5);
    });
}

#[test]
fn clock_and_autosave_only_advance_in_world() {
    with_game(|game, root| {
        start(game);
        let input = Input::new();
        let s = game.scenes.shared_mut();
        s.autosave = Timer::repeating(0.1);
        s.game.state.clock.set_speed(4.);
        game.scenes.replace(Screen::new(Page::Options));
        game.update(0.1, &input);
        assert_eq!(game.scenes.shared().game.state.clock.elapsed(), 0.);
        assert!(!root.join("slot-0.json").exists());
        game.scenes.replace(Screen::new(Page::World));
        game.update(0.1, &input);
        assert!(root.join("slot-0.json").exists());
        let s = &mut game.scenes.shared_mut().game.state;
        assert_eq!(s.calendar.minute(), 2);
        s.paused = true;
        game.update(0.1, &input);
        assert!(game.scenes.is_transitioning());
        assert_eq!(game.scenes.shared().game.state.calendar.minute(), 2);
    });
}

#[test]
fn preferences_restore_window_keys_and_gameplay() {
    with_game(|game, root| {
        let s = game.scenes.shared_mut();
        s.fullscreen();
        s.prefs.options.music_volume = 0.25;
        s.prefs
            .options
            .bindings
            .insert("USE".into(), vec![Key::R.into()]);
        s.prefs.run = true;
        s.persist();
        let prefs = Preferences::load(root).unwrap();
        prefs.apply(&mut s.game);
        assert!(s.game.state.auto_run);
        assert!(prefs.options.fullscreen);
        assert_eq!(prefs.options.music_volume, 0.25);
        assert_eq!(
            s.game.actions.bindings(controls::Action::Interact),
            [
                veyra::Binding::Key(Key::R),
                veyra::GamepadButton::South.into()
            ]
        );
        assert_eq!(game.take_window_requests().fullscreen, Some(true));
    });
}

#[test]
fn menu_language_and_size_survive_loading_another_slot() {
    with_game(|game, root| {
        start(game);
        let s = game.scenes.shared_mut();
        assert!(s.save(1));
        let v = &mut s.game;
        v.state.menu = Some(4);
        for select in [0, 1] {
            v.state.tick(
                0.,
                Controls {
                    select,
                    toggle: true,
                    ..Default::default()
                },
                &v.world,
            );
        }
        assert_eq!(v.state.strings.text("START GAME"), "START SPEL");
        assert!(v.state.large_ui);
        v.render();
        assert_eq!(v.menus.ui.scale(), 1.);
        game.update(0.01, &Input::new());
        let s = game.scenes.shared_mut();
        s.persist();
        let prefs = Preferences::load(root).unwrap();
        assert!(prefs.large_ui && prefs.dutch);
        assert!(s.load(1));
        assert!(s.game.state.large_ui);
        assert_eq!(s.game.state.strings.locale(), "nl");
        assert!(s.game.state.sparks.particles().is_empty());
    });
}

#[test]
fn render_game_pages() {
    with_game(|game, _| {
        let mut c = Canvas::new(480, 320);
        let mut frames = Vec::new();
        for page in [
            Page::Title,
            Page::Options,
            Page::Profile,
            Page::Files,
            Page::World,
            Page::Pause,
        ] {
            if page == Page::Files {
                storage::save(
                    &game.scenes.shared().root,
                    1,
                    &game.scenes.shared().game.state,
                )
                .unwrap();
            }
            if page == Page::World {
                start(game);
                game.scenes
                    .shared_mut()
                    .game
                    .state
                    .calendar
                    .set_time(1, 23, 0)
                    .unwrap();
            }
            if page == Page::Pause {
                game.scenes.shared_mut().game.state.paused = true;
            }
            game.scenes.replace(Screen::new(page));
            game.draw(&mut c);
            assert!(!frames.contains(&c.pixels));
            frames.push(c.pixels.clone());
        }
        for i in 0..4 {
            start(game);
            let s = &mut game.scenes.shared_mut().game.state;
            s.paused = false;
            s.help = i == 1;
            s.menu = (i == 0).then_some(0);
            if i == 2 {
                s.farm.inventory();
            }
            if i == 3 {
                s.farm.panel_input(&Controls {
                    menu: true,
                    ..Default::default()
                });
                s.farm.interact(SHOP + Vec2::new(0., 10.));
            }
            game.draw(&mut c);
            assert!(!frames.contains(&c.pixels));
            frames.push(c.pixels.clone());
        }
    });
}

#[test]
fn older_slot_without_names_gets_defaults() {
    with_game(|game, root| {
        start(game);
        let s = game.scenes.shared_mut();
        assert!(s.save(1));
        let slot = root.join("slot-1.json");
        let text = fs::read_to_string(&slot).unwrap();
        let start = text.find("\"names\":").unwrap();
        let end = start + text[start..].find("},").unwrap() + 2;
        fs::write(slot, format!("{}{}", &text[..start], &text[end..])).unwrap();
        assert!(s.load(1));
        assert_eq!(s.game.state.names.player, Names::default().player);
    });
}

#[test]
fn debug_views_render_and_close_without_changing_the_scene() {
    with_game(|game, _| {
        assert_eq!(game.scenes.active_name(), Some("Title"));
        start(game);
        assert!(game.profiler().is_none());
        let mut c = Canvas::new(480, 320);
        game.draw(&mut c);
        let original = c.pixels.clone();
        let mut views = Vec::new();
        for _ in 0..4 {
            game.debug.cycle();
            let profiler = game.profiler().unwrap();
            assert!(profiler.average().is_none());
            for _ in 0..45 {
                profiler.record(veyra::FrameTimings {
                    interval: std::time::Duration::from_millis(16),
                    update: std::time::Duration::from_millis(1),
                    draw: std::time::Duration::from_millis(6),
                    present: std::time::Duration::from_millis(2),
                });
            }
            game.draw(&mut c);
            assert!(c.pixels != original);
            assert!(!views.contains(&c.pixels));
            views.push(c.pixels.clone());
        }
        game.debug.cycle();
        game.draw(&mut c);
        assert!(game.profiler().is_none());
        assert_eq!(game.scenes.active_name(), Some("World"));
        assert!(c.pixels == original);
    });
}
