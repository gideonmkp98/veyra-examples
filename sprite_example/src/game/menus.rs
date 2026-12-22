use super::*;
use veyra::{Key, Rect, ScrollState, Ui, UiControl, UiLayout};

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
            return ui::settings(c).to_vec();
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
            20..=24 => {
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
        let items = self.items(c, s);
        if items.is_empty() {
            self.ui.reset();
            self.scroll.reset();
            return;
        }
        self.ui.update_with_viewport(input, &items, view);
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
        let (x, y) = ui::panel_offset(c);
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
                Rect::new(x + 64., y + 44., 352., 216.),
                "CLOVER CROSSING   /   SETTINGS",
            );
            let items = ui::settings(c);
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
                    c.fill_bounds(items[i].bounds, u.theme.button_hover);
                }
                u.checkbox(c, items[i], label, value);
            }
            let cap = s
                .fps_cap
                .map_or_else(|| "UNLIMITED".to_string(), |v| v.to_string());
            u.button(c, items[4], &format!("FPS LIMIT   /   {cap}"));
            u.label_colored(
                c,
                Rect::new(x + 82., y + 229., 320., 22.),
                "ARROWS / CHANGE     O OR TAB / BACK",
                ui::GOLD,
            );
        } else if s.help {
            u.dialog(
                c,
                Rect::new(x + 58., y + 23., 364., 274.),
                "CLOVER CROSSING   /   CONTROLS",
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
                        "{} {} {} {} / ARROWS",
                        key(Up),
                        key(Left),
                        key(Down),
                        key(Right)
                    ),
                    "WALK   /   SHIFT TO RUN",
                ),
                (format!("{use_key} / SPACE"), "GATHER 6 HERBS AND DELIVER"),
                (format!("{} / CLICK", key(Mine)), "MINE THE BLUE CRYSTALS"),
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
                u.label(c, line.next_rect(208.), right);
            }
            u.button(c, back(c), "H OR TAB   /   BACK");
        } else if s.paused {
            u.dialog(
                c,
                Rect::new(x + 69., y + 69., 342., 175.),
                "CLOVER CROSSING   /   PAUSED",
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
                "THE VILLAGE CLOCK IS PAUSED",
            );
            u.label(
                c,
                Rect::new(x + 90., y + 144., 300., 18.),
                "O / SETTINGS    TAB / RETURN",
            );
        } else if let Some(row) = s.title
            && s.performance.is_none()
        {
            ui::title(c, assets, u, row, s.started, &s.names.farm);
        }
    }
}

fn back(c: &Canvas) -> UiControl {
    let (x, y) = ui::panel_offset(c);
    UiControl::new(30, Rect::new(x + 83., y + 257., 314., 24.))
}
