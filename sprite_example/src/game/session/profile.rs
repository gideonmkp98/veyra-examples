use super::*;
use veyra::{FontStore, Rect, TextEdit, UiControl, UiLayout};

pub(super) struct Profile {
    ui: Ui,
    fields: [TextEdit; 2],
    fonts: FontStore,
    seconds: f32,
}

fn controls(c: &Canvas) -> [UiControl; 4] {
    let (x, y) = ui::panel_offset(c);
    let mut list = UiLayout::vertical(Rect::new(x + 76., y + 86., 328., 170.))
        .with_spacing(0.)
        .with_padding(8.);
    let player = list.next_rect(26.);
    list.space(26.);
    let farm = list.next_rect(26.);
    list.space(40.);
    let mut row = UiLayout::horizontal(list.next_rect(26.)).with_spacing(8.);
    [
        UiControl::new(1, player),
        UiControl::new(2, farm),
        UiControl::new(3, row.next_rect(152.)),
        UiControl::new(4, row.next_rect(152.)),
    ]
}

impl Profile {
    pub fn new(names: &Names) -> Self {
        let mut ui = Ui::with_theme(ui::theme());
        ui.set_focus(1);
        let mut player = TextEdit::new(&names.player, 16);
        player.select(0, player.len());
        Self {
            ui,
            fields: [player, TextEdit::new(&names.farm, 18)],
            fonts: FontStore::new("."),
            seconds: 0.,
        }
    }
    fn names(&self) -> Option<Names> {
        let player = self.fields[0].text().trim();
        let farm = self.fields[1].text().trim();
        (!player.is_empty() && !farm.is_empty()).then(|| Names {
            player: player.into(),
            farm: farm.into(),
        })
    }
    pub fn update(&mut self, s: &mut Session, dt: f32, input: &Input) -> SceneAction<Session> {
        self.seconds += dt;
        let items = controls(&s.game.frame);
        if let Some(view) = s.game.viewport {
            self.ui.update_with_viewport(input, &items, view);
        }
        if self.ui.clicked(3) || input.is_key_just_pressed(Key::F3) {
            return Page::base(&s.game.state).enter();
        }
        for (item, field) in items.iter().zip(&mut self.fields) {
            self.ui.update_text_field(input, &self.fonts, *item, field);
        }
        let enter = input.is_key_just_pressed(Key::Enter);
        if enter && self.ui.is_focused(1) {
            self.ui.set_focus(2);
            let field = &mut self.fields[1];
            field.select(0, field.len());
        } else if (self.ui.clicked(4) || enter)
            && let Some(names) = self.names()
        {
            s.game.state.names = names;
            return Page::base(&s.game.state).enter();
        }
        SceneAction::stay()
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        let (x, y) = ui::panel_offset(c);
        self.ui.dialog(
            c,
            Rect::new(x + 58., y + 35., 364., 235.),
            "CLOVER CROSSING   /   PROFILE",
        );
        let items = controls(c);
        for ((control, label), edit) in items
            .iter()
            .zip(["PLAYER NAME", "FARM NAME"])
            .zip(&mut self.fields)
        {
            let b = control.bounds;
            self.ui
                .label_colored(c, Rect::new(b.x, b.y - 22., b.w, 20.), label, ui::GOLD);
            self.ui
                .text_field(c, &self.fonts, *control, edit, self.seconds);
        }
        let valid = self.names().is_some();
        self.ui.label(
            c,
            Rect::new(x + 84., y + 175., 312., 30.),
            if valid {
                "TAB / NEXT FIELD    NAMES ARE SAVED WITH YOUR GAME"
            } else {
                "PLEASE FILL IN BOTH NAMES"
            },
        );
        self.ui.button(c, items[2], "F3 / CANCEL");
        self.ui.button(c, items[3].with_enabled(valid), "APPLY");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editing_is_local_until_validated() {
        let names = Names::default();
        let mut profile = Profile::new(&names);
        profile.fields[0].insert("   ");
        assert!(profile.names().is_none());
        profile.fields[0].insert("Sam");
        assert_eq!(profile.names().unwrap().player, "Sam");
        assert_eq!(names.player, "Robin");
    }
}
