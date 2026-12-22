use super::*;
use controls::REBIND;
use veyra::{Binding, Rect, UiControl, UiLayout};

const RESOLUTIONS: [(u32, u32); 4] = [(960, 640), (1280, 720), (1440, 960), (1920, 1080)];

pub(super) struct Panel {
    ui: Ui,
    capture: Option<usize>,
    confirm: Option<usize>,
    saves: [Option<String>; 4],
}

fn rect(c: &Canvas, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let (dx, dy) = ui::panel_offset(c);
    Rect::new(dx + x, dy + y, w, h)
}

fn shortcuts(game: &Village) -> Vec<UiControl> {
    let s = &game.state;
    if s.performance.is_some()
        || s.help
        || s.farm.open()
        || (s.title.is_none() && !s.paused && s.menu.is_none())
    {
        return vec![];
    }
    let c = &game.frame;
    let pause = s.paused && s.menu.is_none();
    let y = if pause { 174. } else { 272. };
    let mut row = UiLayout::horizontal(rect(c, 90., y, 300., 23.)).with_spacing(6.);
    let mut list = vec![
        UiControl::new(1, row.next_rect(96.)),
        UiControl::new(2, row.next_rect(96.)),
        UiControl::new(4, row.next_rect(96.)),
    ];
    if pause {
        list.push(UiControl::new(3, rect(c, 90., 204., 300., 25.)));
    }
    list
}

fn widgets(page: Page, s: &Session, occupied: [bool; 4]) -> Vec<UiControl> {
    let c = &s.game.frame;
    let mut list = Vec::new();
    let mut item = |x, y, w, enabled| {
        list.push(
            UiControl::new(list.len() as u64 + 1, rect(c, x, y, w, 22.)).with_enabled(enabled),
        )
    };
    if page == Page::Files {
        for (i, exists) in occupied.into_iter().enumerate() {
            item(205., 76. + i as f32 * 42., 90., exists);
        }
        for i in 1..=3 {
            item(304., 76. + i as f32 * 42., 94., s.game.state.started);
        }
    } else {
        for i in 0..3 {
            item(177., 59. + i as f32 * 25., 210., true);
        }
        item(80., 139., 150., true);
        item(238., 139., 162., true);
        for i in 0..6 {
            item(
                80. + (i % 3) as f32 * 108.,
                188. + (i / 3) as f32 * 26.,
                104.,
                true,
            );
        }
        item(80., 257., 150., true);
    }
    item(250., 257., 150., true);
    list
}

impl Panel {
    pub fn new() -> Self {
        let ui = Ui::with_theme(ui::theme());
        Self {
            ui,
            capture: None,
            confirm: None,
            saves: Default::default(),
        }
    }

    pub fn shortcuts(&mut self, game: &mut Village, input: &Input) -> Option<Page> {
        if let Some(view) = game.viewport {
            self.ui.update_with_viewport(input, &shortcuts(game), view);
            if input.is_key_just_pressed(Key::Tab) {
                self.ui.clear_focus();
            }
        }
        if input.is_key_just_pressed(Key::F5) || self.ui.clicked(1) {
            Some(Page::Files)
        } else if input.is_key_just_pressed(Key::F2) || self.ui.clicked(2) {
            Some(Page::Options)
        } else if input.is_key_just_pressed(Key::F3) || self.ui.clicked(4) {
            Some(Page::Profile)
        } else if self.ui.clicked(3) {
            game.state.paused = false;
            Some(Page::World)
        } else {
            None
        }
    }

    pub fn update(&mut self, page: Page, s: &mut Session, input: &Input) -> SceneAction<Session> {
        let close = if page == Page::Files {
            Key::F5
        } else {
            Key::F2
        };
        if input.is_key_just_pressed(close) || input.is_key_just_pressed(Key::Backspace) {
            return Page::base(&s.game.state).enter();
        }
        if self.capture.is_some() && input.is_mouse_just_pressed(veyra::MouseButton::Left) {
            self.capture = None;
        }
        if let Some(i) = self.capture {
            self.rebind(i, s, input);
            return SceneAction::stay();
        }
        let items = widgets(page, s, self.saves.each_ref().map(Option::is_some));
        if let Some(view) = s.game.viewport {
            self.ui.update_with_viewport(input, &items, view);
        }
        if self.ui.clicked(items.last().unwrap().id) {
            return Page::base(&s.game.state).enter();
        }
        if page == Page::Files {
            for i in 0..4 {
                if self.ui.clicked(items[i].id) && s.load(i) {
                    return Page::World.enter();
                }
                if i > 0 && self.ui.clicked(items[i + 3].id) {
                    if self.saves[i].is_some() && self.confirm != Some(i) {
                        self.confirm = Some(i);
                    } else {
                        if s.save(i) {
                            self.saves[i] = storage::describe(&s.root, i);
                        }
                        self.confirm = None;
                    }
                }
            }
        } else {
            let opts = &mut s.prefs.options;
            let mut changed = false;
            for (item, value) in items.iter().zip([
                &mut opts.master_volume,
                &mut opts.music_volume,
                &mut opts.sfx_volume,
            ]) {
                changed |= self.ui.update_slider(*item, value, 0., 1.);
            }
            if self.ui.clicked(5) {
                let index = RESOLUTIONS
                    .iter()
                    .position(|&size| size == (opts.width, opts.height))
                    .map_or(0, |i| (i + 1) % RESOLUTIONS.len());
                (opts.width, opts.height) = RESOLUTIONS[index];
                changed = true;
            }
            if self.ui.clicked(12) {
                opts.bindings.clear();
                changed = true;
            }
            if changed {
                s.prefs.apply(&mut s.game);
                s.changed();
            }
            if self.ui.clicked(4) {
                s.fullscreen();
            }
            self.capture = (0..6).find(|i| self.ui.clicked(*i as u64 + 6));
        }
        SceneAction::stay()
    }

    fn rebind(&mut self, i: usize, s: &mut Session, input: &Input) {
        use Key::*;
        let keys = [
            A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
        ];
        let Some(key) = keys.into_iter().find(|&k| input.is_key_just_pressed(k)) else {
            return;
        };
        let (name, action, _) = REBIND[i];
        if [H, I, M, O, P, Q].contains(&key)
            || REBIND.iter().any(|&(_, a, _)| {
                a != action && s.game.actions.bindings(a).contains(&Binding::Key(key))
            })
        {
            s.message("KEY IN USE / PICK ANOTHER");
            return;
        }
        let mut buttons = controls::bindings().bindings(action).to_vec();
        buttons[0] = key.into();
        s.prefs.options.bindings.insert(name.into(), buttons);
        s.game.actions = controls::configured(&s.prefs.options);
        self.capture = None;
        s.changed();
    }

    pub fn refresh(&mut self, s: &Session) {
        self.saves = std::array::from_fn(|i| storage::describe(&s.root, i));
    }

    pub fn draw(&self, page: Page, s: &Session, c: &mut Canvas) {
        let ui = &self.ui;
        if !matches!(page, Page::Files | Page::Options) {
            draw_shortcuts(ui, &shortcuts(&s.game), c);
            return;
        }
        let files = page == Page::Files;
        let items = widgets(page, s, self.saves.each_ref().map(Option::is_some));
        ui.dialog(
            c,
            rect(c, 58., 18., 364., 273.),
            if files {
                "CLOVER CROSSING   /   SAVE FILES"
            } else {
                "CLOVER CROSSING   /   OPTIONS"
            },
        );
        if files {
            for i in 0..4 {
                let y = 76. + i as f32 * 42.;
                let name = if i == 0 {
                    "AUTOSAVE".into()
                } else {
                    format!("SLOT 0{i}")
                };
                ui.label_colored(c, rect(c, 81., y - 5., 120., 18.), &name, ui::GOLD);
                if let Some(detail) = &self.saves[i] {
                    ui.label(c, rect(c, 81., y + 9., 120., 18.), detail);
                }
                ui.button(
                    c,
                    items[i],
                    if self.saves[i].is_some() {
                        "LOAD"
                    } else {
                        "EMPTY"
                    },
                );
                if i > 0 {
                    ui.button(
                        c,
                        items[i + 3],
                        if self.confirm == Some(i) {
                            "OVERWRITE?"
                        } else {
                            "SAVE"
                        },
                    );
                }
            }
            ui.label(
                c,
                rect(c, 81., 254., 164., 28.),
                if s.game.state.started {
                    "AUTO / 60 SEC"
                } else {
                    "START TO SAVE"
                },
            );
        } else {
            let o = &s.prefs.options;
            for (i, (name, v)) in [
                ("MASTER", o.master_volume),
                ("MUSIC", o.music_volume),
                ("SFX", o.sfx_volume),
            ]
            .into_iter()
            .enumerate()
            {
                ui.label(
                    c,
                    rect(c, 80., 59. + i as f32 * 25., 95., 22.),
                    &format!("{name}  {:.0}%", v * 100.),
                );
                ui.slider(c, items[i], v, 0., 1.);
            }
            ui.button(
                c,
                items[3],
                if o.fullscreen {
                    "FULLSCREEN  ON"
                } else {
                    "FULLSCREEN  OFF"
                },
            );
            ui.button(
                c,
                items[4],
                &format!("{} X {} / RESTART", o.width, o.height),
            );
            ui.label_colored(
                c,
                rect(c, 80., 164., 320., 22.),
                if self.capture.is_some() {
                    "PRESS A FREE LETTER / CLICK TO CANCEL"
                } else {
                    "KEYS   /   SELECT AN ACTION"
                },
                ui::GOLD,
            );
            for (i, (name, action, _)) in REBIND.into_iter().enumerate() {
                let key = match s.game.actions.bindings(action).first() {
                    Some(Binding::Key(k)) => format!("{k:?}"),
                    _ => "-".into(),
                };
                ui.button(
                    c,
                    items[5 + i],
                    &format!(
                        "{name}  /  {}",
                        if self.capture == Some(i) { "..." } else { &key }
                    ),
                );
            }
            ui.button(c, items[11], "RESET KEYS");
        }
        ui.button(c, *items.last().unwrap(), "BACK  /  BACKSPACE");
    }
}

fn draw_shortcuts(ui: &Ui, buttons: &[UiControl], c: &mut Canvas) {
    for (&button, label) in
        buttons
            .iter()
            .zip(["F5 / SAVES", "F2 / OPTIONS", "F3 / PROFILE", "P  /  RESUME"])
    {
        ui.button(c, button, label);
    }
}

pub(in crate::game) fn preview(game: &mut Village) {
    let buttons = shortcuts(game);
    draw_shortcuts(&Panel::new().ui, &buttons, &mut game.frame);
}
