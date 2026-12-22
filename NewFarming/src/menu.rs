use crate::{
    farm::{Farm, Mode},
    settings::Settings,
    ui::{Cursor, inside},
};
use veyra::{Input, Key};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Resume,
    Options,
    Help,
    Restart,
    Home,
    Back,
    Reset,
    Quit,
    Exit,
    Change(usize),
}
pub struct Button {
    pub y: i32,
    pub text: &'static str,
    pub action: Action,
}
impl Button {
    pub fn hit(&self, m: Cursor) -> bool {
        inside(m, 139, self.y, 154, 20)
    }
}
pub struct Menu {
    pub settings: Settings,
    pub saved: bool,
    pub selected: usize,
    pub session: bool,
    pub exit_requested: bool,
    parent: Mode,
}
impl Menu {
    pub fn new() -> Self {
        Self {
            settings: Settings::load(),
            saved: true,
            selected: 0,
            session: false,
            exit_requested: false,
            parent: Mode::Title,
        }
    }
    pub fn buttons(&self, mode: Mode) -> Vec<Button> {
        use Action::*;
        let mut rows = Vec::new();
        let mut add = |y, text, action| rows.push(Button { y, text, action });
        match mode {
            Mode::Title | Mode::Pause => {
                add(
                    92,
                    if self.session {
                        "Verder spelen"
                    } else {
                        "Spelen"
                    },
                    Resume,
                );
                add(116, "Instellingen", Options);
                add(140, "Zo speel je", Help);
                if mode == Mode::Pause {
                    add(164, "Naar startscherm", Home);
                } else if self.session {
                    add(164, "Nieuwe ronde", Restart);
                }
                if mode == Mode::Title {
                    if self.session {
                        for (i, b) in rows.iter_mut().enumerate() {
                            b.y = 87 + i as i32 * 22;
                        }
                    }
                    rows.push(Button {
                        y: if self.session { 175 } else { 164 },
                        text: "Afsluiten",
                        action: Quit,
                    });
                }
            }
            Mode::Options => {
                for (i, t) in [
                    "Beeldschaal",
                    "Beelden per seconde",
                    "Visuele effecten",
                    "Speltips",
                ]
                .into_iter()
                .enumerate()
                {
                    add(65 + 24 * i as i32, t, Change(i));
                }
                add(179, "Terug", Back);
            }
            Mode::Help => add(179, "Terug", Back),
            Mode::Quit => {
                add(120, "Annuleren", Back);
                add(145, "Afsluiten", Exit);
            }
            Mode::Restart => {
                add(120, "Annuleren", Back);
                add(145, "Nieuwe ronde starten", Reset);
            }
            _ => {}
        }
        rows
    }
    fn act(&mut self, f: &mut Farm, action: Action) {
        use Action::*;
        self.selected = 0;
        match action {
            Resume => {
                self.session = true;
                f.mode = Mode::Play;
            }
            Home => f.mode = Mode::Title,
            Exit => self.exit_requested = true,
            Options | Help | Restart | Quit => {
                self.parent = f.mode;
                f.mode = match action {
                    Options => Mode::Options,
                    Help => Mode::Help,
                    Quit => Mode::Quit,
                    _ => Mode::Restart,
                };
            }
            Back => f.mode = self.parent,
            Reset => {
                *f = Farm::default();
                self.session = true;
            }
            Change(i) => {
                self.selected = i;
                self.settings.change(i);
                self.saved = self.settings.save().is_ok();
            }
        }
    }
    pub fn update(&mut self, f: &mut Farm, input: &Input, mouse: Cursor, moved: bool, click: bool) {
        let buttons = self.buttons(f.mode);
        let key = |k| input.is_key_just_pressed(k);
        let hover = buttons.iter().position(|b| b.hit(mouse));
        if key(Key::Escape) {
            match f.mode {
                Mode::Title => {
                    if self.session {
                        self.act(f, Action::Resume)
                    }
                }
                Mode::Pause => self.act(f, Action::Resume),
                _ => self.act(f, Action::Back),
            }
            return;
        }
        if (moved || click)
            && let Some(i) = hover
        {
            self.selected = i;
        }
        if key(Key::Down) || key(Key::Tab) {
            self.selected = (self.selected + 1) % buttons.len();
        }
        if key(Key::Up) {
            self.selected = (self.selected + buttons.len() - 1) % buttons.len();
        }
        if key(Key::Enter) || key(Key::Space) || click && hover.is_some() {
            self.act(f, buttons[self.selected].action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quit_requires_confirmation() {
        let mut menu = Menu::new();
        let mut farm = Farm::default();
        menu.act(&mut farm, Action::Quit);
        menu.update(&mut farm, &Input::new(), (200, 125), false, true);
        assert!(!menu.exit_requested);
        menu.act(&mut farm, Action::Quit);
        menu.update(&mut farm, &Input::new(), (200, 150), false, true);
        assert!(menu.exit_requested);
    }

    #[test]
    fn menus_keep_the_round_until_confirmed() {
        let mut f = Farm {
            mode: Mode::Pause,
            coins: 42,
            ..Farm::default()
        };
        let mut menu = Menu::new();
        menu.act(&mut f, Action::Options);
        f.tick(1.0);
        assert_eq!(f.time, 0.);
        menu.act(&mut f, Action::Back);
        assert_eq!(f.mode, Mode::Pause);
        menu.act(&mut f, Action::Home);
        menu.act(&mut f, Action::Restart);
        menu.act(&mut f, Action::Back);
        assert_eq!(f.mode, Mode::Title);
        assert_eq!(f.coins, 42);
        menu.act(&mut f, Action::Restart);
        menu.act(&mut f, Action::Reset);
        assert_eq!(f.coins, 0);
        assert_eq!(f.mode, Mode::Play);
    }
}
