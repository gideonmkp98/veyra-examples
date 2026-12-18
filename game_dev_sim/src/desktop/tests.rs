use super::*;
use crate::App;
use veyra::Game;
#[test]
fn clock_and_menus() {
    let mut ui = Desktop::default();
    let mut s = Studio::default();
    ui.act(&mut s, Resume);
    ui.act(&mut s, Go(Computer));
    ui.act(&mut s, Start(GAMES[0]));
    ui.act(&mut s, Schedule(Task::Graphics));
    ui.tick(&mut s, 7.);
    assert_eq!(s.progress(), 0.5);
    ui.act(&mut s, Pause);
    ui.tick(&mut s, 40.);
    ui.act(&mut s, Speed(2));
    ui.act(&mut s, Go(Menu));
    ui.act(&mut s, Go(Performance));
    ui.tick(&mut s, 5.);
    assert_eq!(s.progress(), 0.5);
    ui.act(&mut s, Go(Menu));
    ui.act(&mut s, Resume);
    assert_eq!(ui.screen, Computer);
    ui.act(&mut s, Go(Office));
    ui.tick(&mut s, 1.8);
    assert_eq!(
        (s.week, s.cash, Task::ALL.map(|t| s.worked(t))),
        (2, 2320, [0, 1, 0])
    );
}
#[test]
fn pending_work_and_upgrades() {
    let mut s = Studio::default();
    s.cash = 1050;
    let mut ui = Desktop::default();
    ui.act(&mut s, Go(Computer));
    ui.act(&mut s, Start(GAMES[0]));
    ui.act(&mut s, Schedule(Task::Promotion));
    ui.act(&mut s, Buy(Upgrade::TurboPc));
    assert_eq!(s.cash, 1050);
    ui.act(&mut s, Cancel);
    ui.act(&mut s, Buy(Upgrade::TurboPc));
    ui.act(&mut s, Buy(Upgrade::TurboPc));
    assert_eq!(s.cash, 650);
    ui.act(&mut s, Schedule(Task::Code));
    ui.tick(&mut s, 9.);
    assert_eq!(s.week, 2);
}
#[test]
fn render_screens() {
    let mut app = App::new(Some(60));
    for a in [
        Go(Menu),
        Resume,
        Go(Computer),
        Start(GAMES[0]),
        Schedule(Task::Code),
        Tab(Page::Market),
        Tab(Page::Accounts),
        Tab(Page::Shop),
        Go(Menu),
        Go(Help),
        Go(Performance),
        Load(20000),
    ] {
        app.ui.act(&mut app.studio, a);
        app.ui.tick(&mut app.studio, 2.);
        app.paint();

        assert!(!app.ui.buttons.is_empty());
    }
    assert_eq!(app.ui.count, 20000);
}

#[test]
fn chair_upgrade() {
    let mut app = App::new(Some(144));
    app.ui.act(&mut app.studio, Tab(Page::Shop));
    app.paint();
    assert_eq!(app.ui.hit(750., 520.), Some(Buy(Upgrade::Aero)));
    app.ui.act(&mut app.studio, Buy(Upgrade::Aero));
    app.ui.act(&mut app.studio, Buy(Upgrade::Aero));
    assert!(app.studio.owns(Upgrade::Aero));
    assert_eq!(app.studio.cash, 2150);
    app.ui.act(&mut app.studio, Start(GAMES[0]));
    app.ui.act(&mut app.studio, Schedule(Task::Code));
    app.ui.tick(&mut app.studio, 5.6);
    assert!((app.studio.progress() - 0.5).abs() < 0.0001);
    app.ui.tick(&mut app.studio, 5.61);
    assert_eq!(Task::ALL.map(|t| app.studio.worked(t)), [1, 0, 0]);
    app.ui.act(&mut app.studio, Buy(Upgrade::TurboPc));
    app.ui.act(&mut app.studio, Schedule(Task::Code));
    app.ui.tick(&mut app.studio, 7.21);
    assert_eq!(Task::ALL.map(|t| app.studio.worked(t)), [2, 0, 0]);
    app.ui.act(&mut app.studio, Schedule(Task::Graphics));
    app.ui.tick(&mut app.studio, 4.5);
    assert_eq!(app.studio.progress(), 0.5);
    app.ui.tick(&mut app.studio, 4.5);
    app.ui.act(&mut app.studio, Publish);
    for _ in 1..RELEASE_LIMIT {
        app.ui.act(&mut app.studio, NextProject);
        app.ui.act(&mut app.studio, Start(GAMES[1]));
        for task in [Task::Code, Task::Code, Task::Code, Task::Graphics] {
            app.ui.act(&mut app.studio, Schedule(task));
            app.ui.tick(&mut app.studio, 10.);
        }
        app.ui.act(&mut app.studio, Publish);
        assert!(app.studio.owns(Upgrade::Aero));
    }
    assert_eq!(app.studio.history.len(), RELEASE_LIMIT);
    app.ui.act(&mut app.studio, NextProject);
    assert!(!app.studio.owns(Upgrade::Aero));
}
#[test]
fn monitor_upgrade() {
    let mut app = App::new(Some(144));
    app.ui.act(&mut app.studio, Tab(Page::Shop));
    app.paint();
    assert_eq!(app.ui.hit(730., 460.), Some(Buy(Upgrade::Prism)));
    app.ui.act(&mut app.studio, Buy(Upgrade::Prism));
    app.ui.act(&mut app.studio, Buy(Upgrade::Prism));
    assert_eq!(app.studio.cash, 2000);
    app.ui.act(&mut app.studio, Go(Office));
    app.paint();
    assert_eq!(app.ui.hit(599., 280.), Some(Go(Computer)));
    app.ui.act(&mut app.studio, Go(Computer));
    app.ui.act(&mut app.studio, Start(GAMES[0]));
    app.ui.act(&mut app.studio, Schedule(Task::Graphics));
    app.ui.tick(&mut app.studio, 7.);
    assert_eq!(Task::ALL.map(|t| app.studio.worked(t)), [0, 1, 0]);
    app.ui.act(&mut app.studio, Buy(Upgrade::TurboPc));
    app.ui.act(&mut app.studio, Schedule(Task::Graphics));
    app.ui.tick(&mut app.studio, 4.5);
    assert_eq!(Task::ALL.map(|t| app.studio.worked(t)), [0, 2, 0]);
    app.ui.act(&mut app.studio, Schedule(Task::Code));
    app.ui.tick(&mut app.studio, 4.5);
    assert_eq!(app.studio.progress(), 0.5);
}
#[test]
fn menu_cycles_frame_limit() {
    let mut app = App::new(Some(144));
    app.paint();
    assert_eq!(app.ui.hit(800., 612.), Some(CycleLimit));
    for next in [
        Some(165),
        Some(240),
        Some(360),
        None,
        Some(60),
        Some(90),
        Some(120),
        Some(144),
    ] {
        app.ui.act(&mut app.studio, CycleLimit);
        assert_eq!(app.frame_limit(Some(144)), next);
    }
}

#[test]
fn office_to_report() {
    let mut app = App::new(Some(60));
    let click = |app: &mut App, x, y, action| {
        app.paint();
        assert_eq!(app.ui.hit(x, y), Some(action));
        app.ui.act(&mut app.studio, action);
    };
    click(&mut app, 225., 612., Resume);
    click(&mut app, 625., 335., Go(Computer));
    click(&mut app, 581., 413., Start(GAMES[1]));
    for x in [220., 220., 220., 560.] {
        click(
            &mut app,
            x,
            358.,
            Schedule(if x < 400. { Task::Code } else { Task::Graphics }),
        );
        app.ui.tick(&mut app.studio, 14.);
    }
    click(&mut app, 805., 535., Publish);
    assert!(matches!(
        app.studio.phase,
        Phase::Report(Release { rating: 10, .. })
    ));
    click(&mut app, 554., 555., NextProject);
    assert_eq!(app.studio.phase, Phase::Pitch);
}
