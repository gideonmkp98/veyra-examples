use super::*;
const INK: u32 = 0x203554;
fn line(canvas: &mut Canvas, y: usize, caption: &str) {
    label(canvas, 277, y, caption, 2, INK);
}

impl Desktop {
    pub(super) fn draw_page(&mut self, canvas: &mut Canvas, studio: &Studio) {
        match self.page {
            Page::Projects => self.project(canvas, studio),
            Page::Market => Self::market(canvas, studio),
            Page::Accounts => Self::accounts(canvas, studio),
            Page::Shop => self.shop(canvas, studio),
        }
    }

    fn market(canvas: &mut Canvas, studio: &Studio) {
        label(canvas, 274, 229, "MARKT.EXE  /  RELEASEKALENDER", 2, WHITE);
        line(canvas, 286, "BRENG JE GAME UIT IN DE JUISTE WEEK VOOR");
        line(canvas, 315, "100 EXTRA VERKOPEN. ELKE KOPIE LEVERT $8 OP.");
        let start = studio.week - (studio.week - 1) % 4;
        for i in 0..4 {
            let y = 365 + i * 53;
            let week = start + 4 * i as i32;
            rect(
                canvas,
                275,
                y,
                608,
                42,
                if i == 0 { MINT } else { 0xcbd6e2 },
            );
            line(
                canvas,
                y + 14,
                &format!(
                    " WEEK {:02} - {:02}      {}",
                    week,
                    week + 3,
                    Studio::trend_at(week).genre
                ),
            );
            if i == 0 {
                label(canvas, 799, y + 14, "NU", 2, INK)
            }
        }
    }

    fn accounts(canvas: &mut Canvas, studio: &Studio) {
        label(canvas, 274, 229, "BOEKHOUDING.EXE  /  RELEASES", 2, WHITE);
        line(canvas, 287, "TITEL           SCORE    VERKOCHT    WINST");
        for (i, release) in studio.history.iter().enumerate() {
            let y = 326 + i * 46;
            line(canvas, y, release.game.title);
            label(canvas, 469, y, &format!("{}/10", release.rating), 2, INK);
            label(canvas, 577, y, &release.copies.to_string(), 2, INK);
            label(canvas, 721, y, &format!("$ {}", release.profit), 2, INK);
        }
        if studio.history.is_empty() {
            line(canvas, 340, "NOG GEEN GAMES UITGEBRACHT.")
        }
        rect(canvas, 277, 466, 604, 3, INK);
        let gear = studio.equipment_cost();
        line(
            canvas,
            495,
            &format!(
                "LOPEND PROJECT   $ {}",
                if studio.phase == Phase::Work {
                    studio.project_cost()
                } else {
                    0
                }
            ),
        );
        line(canvas, 528, &format!("APPARATUUR       $ {gear}"));
        line(canvas, 561, &format!("SALDO            $ {}", studio.cash));
    }

    fn shop(&mut self, canvas: &mut Canvas, studio: &Studio) {
        label(canvas, 274, 229, "WINKEL.EXE  /  UPGRADES", 2, WHITE);
        for (i, item) in Upgrade::ALL.into_iter().enumerate() {
            let (title, desc) = item.listing();
            let y = 266 + i * 79;
            label(canvas, 277, y, title, 3, INK);
            line(canvas, y + 33, desc);
            if studio.can_buy(item) {
                self.button(
                    canvas,
                    (675, y, 200),
                    &format!("KOOP / $ {}", item.price()),
                    Buy(item),
                    false,
                );
            } else {
                label(
                    canvas,
                    675,
                    y + 16,
                    if studio.owns(item) {
                        "IN BEZIT"
                    } else {
                        "NIET BESCHIKBAAR"
                    },
                    2,
                    INK,
                )
            }
        }

        line(
            canvas,
            562,
            if matches!(studio.phase, Phase::Report(_)) {
                "WINKEL GESLOTEN TIJDENS HET VERKOOPRAPPORT."
            } else {
                "BUDGET VOOR DE EERSTE 3 WEKEN BLIJFT VRIJ."
            },
        );
    }
}
