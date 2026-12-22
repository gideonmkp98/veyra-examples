use super::*;
use veyra::{Key, Rect, ScrollState, Ui, UiControl, UiLayout};

pub(super) fn translations() -> veyra::Localization {
    let mut strings = veyra::Localization::new("en");
    strings
        .load_json("nl", include_str!("nl.json"))
        .expect("invalid Dutch menu catalog");
    strings
}

impl State {
    fn dialog_scale(&self) -> f32 {
        if self.large_ui
            && (self.menu.is_some() || (self.paused && !self.help && self.title.is_none()))
        {
            1.15
        } else {
            1.
        }
    }
}

pub(super) struct Menus {
    pub ui: Ui,
    scroll: ScrollState,
}

impl Menus {
    pub fn new() -> Self {
        Self {
            ui: Ui::with_theme(ui::theme()),
            scroll: ScrollState::new(),
        }
    }

    fn items(&self, c: &Canvas, s: &State) -> Vec<UiControl> {
        if s.performance.is_some() {
            return vec![];
        }
        if s.farm.open() {
            return s.farm.items(c, &self.scroll);
        }
        if s.menu.is_some() {
            return ui::settings(c, &self.ui).to_vec();
        }
        if s.help {
            return vec![back(c)];
        }
        if s.title.is_some() {
            return ui::titles(c).to_vec();
        }
        vec![]
    }

    fn activate(s: &State, id: u64, ctl: &mut Controls) {
        match id {
            10..=13 => {
                ctl.select = (id - 10) as i32 - s.title.unwrap_or(0) as i32;
                ctl.confirm = true;
            }
            20..=26 => {
                ctl.select = (id - 20) as i32 - s.menu.unwrap_or(0) as i32;
                ctl.toggle = true;
            }
            30 => ctl.help = true,
            40..=47 => s.farm.choose((id - 40) as usize, ctl),
            48 => ctl.inventory = true,
            _ => {}
        }
    }

    pub fn update(
        &mut self,
        c: &Canvas,
        s: &State,
        input: &Input,
        view: Option<PixelViewport>,
        ctl: &mut Controls,
    ) {
        let Some(view) = view else {
            return;
        };
        self.ui.set_scale(s.dialog_scale());
        let items = self.items(c, s);
        if items.is_empty() {
            self.ui.set_scale(1.);
            self.ui.reset();
            self.scroll.reset();
            return;
        }
        self.ui.update_with_viewport(input, &items, view);
        self.ui.set_scale(1.);
        if s.farm.open() {
            s.farm.scroll(&self.ui, c, &mut self.scroll, ctl);
        } else {
            self.scroll.reset();
        }
        // Enter en spatie volgen de geselecteerde rij, ook na een muisklik.
        if input.is_mouse_just_released(veyra::MouseButton::Left)
            && let Some(item) = items.iter().find(|item| self.ui.clicked(item.id))
        {
            Self::activate(s, item.id, ctl);
        }
        if input.is_key_just_pressed(Key::Tab) || ctl.select != 0 {
            self.ui.clear_focus();
        }
    }

    #[cfg(test)]
    pub fn click(&self, c: &Canvas, s: &State, at: Vec2, ctl: &mut Controls) {
        if let Some(item) = self.items(c, s).iter().find(|item| {
            item.enabled
                && item.bounds.contains(at)
                && (!(40..=47).contains(&item.id) || Farm::list_bounds(c).contains(at))
        }) {
            Self::activate(s, item.id, ctl);
        }
    }

    pub fn draw(
        &mut self,
        c: &mut Canvas,
        s: &State,
        assets: &Catalog,
        map: &InputMap<controls::Action>,
    ) {
        let u = &mut self.ui;
        u.set_scale(s.dialog_scale());
        let (x, y) = ui::dialog_offset(c, u);
        let tr = |key| s.strings.text(key);
        if s.farm.open() {
            s.farm.panel(
                c,
                assets,
                if s.complete { 0 } else { s.count() },
                u,
                &self.scroll,
            );
        } else if let Some(row) = s.menu {
            u.dialog(
                c,
                Rect::new(x + 64., y + 26., 352., 268.),
                tr("CLOVER CROSSING   /   SETTINGS"),
            );
            let items = ui::settings(c, u);
            u.set_focus(items[row].id);
            for (i, (label, value)) in [
                ("FPS COUNTER", s.show_fps),
                ("SMOOTH CAMERA", s.smooth_camera),
                ("ALWAYS RUN", s.auto_run),
                ("MINIMAP", s.minimap),
            ]
            .into_iter()
            .enumerate()
            {
                if row == i || u.is_hovered(items[i].id) {
                    c.fill_bounds(u.canvas_rect(items[i].bounds), u.theme.button_hover);
                }
                u.checkbox(c, items[i], tr(label), value);
            }
            let cap = s
                .fps_cap
                .map_or_else(|| tr("UNLIMITED").to_string(), |v| v.to_string());
            u.button(c, items[4], tr("MENU LANGUAGE / ENGLISH"));
            u.button(
                c,
                items[5],
                tr(if s.large_ui {
                    "MENU SIZE / LARGE"
                } else {
                    "MENU SIZE / NORMAL"
                }),
            );
            u.button(c, items[6], &format!("{}   /   {cap}", tr("FPS LIMIT")));
            u.label_colored(
                c,
                Rect::new(x + 82., y + 256., 320., 22.),
                tr("ARROWS / CHANGE     O OR TAB / BACK"),
                ui::GOLD,
            );
        } else if s.help {
            u.dialog(
                c,
                Rect::new(x + 58., y + 23., 364., 274.),
                tr("CLOVER CROSSING   /   CONTROLS"),
            );
            let mut list = UiLayout::vertical(Rect::new(x + 68., y + 58., 344., 190.))
                .with_padding(5.)
                .with_spacing(1.);
            let key = |a| match map.bindings(a).first() {
                Some(veyra::Binding::Key(k)) => format!("{k:?}"),
                _ => "-".into(),
            };
            use controls::Action::*;
            let use_key = key(Interact);
            for (left, right) in [
                (
                    format!(
                        "{} {} {} {} / {}",
                        key(Up),
                        key(Left),
                        key(Down),
                        key(Right),
                        tr("ARROWS")
                    ),
                    "WALK   /   SHIFT TO RUN",
                ),
                (
                    format!("{use_key} / {}", tr("SPACE")),
                    "GATHER 6 HERBS AND DELIVER",
                ),
                (
                    format!("{} / {}", key(Mine), tr("CLICK")),
                    "MINE THE BLUE CRYSTALS",
                ),
                (use_key.clone(), "CAST AND REEL AT THE PIER"),
                ("I / 1 2 3".into(), "BAG AND SEEDS"),
                (use_key, "SHOP / PLANT / WATER / HARVEST"),
                ("M / Q".into(), "MAP / TRAIL"),
                ("- / =".into(), "SLOWER / FASTER DAYS"),
                ("O / P / F11".into(), "SETTINGS / PAUSE / FULLSCREEN"),
                ("F2 / F3 / F5".into(), "OPTIONS / PROFILE / SAVES"),
            ] {
                let mut line = UiLayout::horizontal(list.next_rect(17.)).with_spacing(6.);
                u.label_colored(c, line.next_rect(116.), &left, ui::GOLD);
                u.label(c, line.next_rect(208.), tr(right));
            }
            u.button(c, back(c), tr("H OR TAB   /   BACK"));
        } else if s.paused {
            u.dialog(
                c,
                Rect::new(x + 69., y + 69., 342., 175.),
                tr("CLOVER CROSSING   /   PAUSED"),
            );
            u.label_colored(
                c,
                Rect::new(x + 90., y + 107., 300., 18.),
                &format!("{}  /  {}", s.names.player, s.names.farm),
                ui::GOLD,
            );
            u.label(
                c,
                Rect::new(x + 90., y + 126., 300., 18.),
                tr("THE VILLAGE CLOCK IS PAUSED"),
            );
            u.label(
                c,
                Rect::new(x + 90., y + 144., 300., 18.),
                tr("O / SETTINGS    TAB / RETURN"),
            );
        } else if let Some(row) = s.title
            && s.performance.is_none()
        {
            ui::title(c, assets, u, row, s.started, &s.names.farm, &s.strings);
        }
        u.set_scale(1.);
    }
}

fn back(c: &Canvas) -> UiControl {
    let (x, y) = ui::panel_offset(c);
    UiControl::new(30, Rect::new(x + 83., y + 257., 314., 24.))
}
