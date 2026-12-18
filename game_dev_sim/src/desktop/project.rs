use super::*;
use crate::art::center;
impl Desktop {
    pub(super) fn project(&mut self, canvas: &mut Canvas, studio: &Studio) {
        match studio.phase {
            Phase::Pitch => self.pitch(canvas),
            Phase::Work => self.production(canvas, studio),
            Phase::Report(report) => self.report(canvas, studio, report),
        }
    }

    fn pitch(&mut self, canvas: &mut Canvas) {
        center(canvas, 580, 190, "KIES JE VOLGENDE GAME", 4, WHITE);
        center(
            canvas,
            580,
            243,
            &format!("KLIK OP EEN HOES   /   DOEL: ${GOAL} NA DRIE GAMES"),
            2,
            MINT,
        );
        for (i, game) in GAMES.into_iter().enumerate() {
            let x = 113 + i * 316;
            let hot = self.hover == Some(Start(game));
            let y = if hot { 282 } else { 292 };
            self.buttons.push((x, 282, 300, 306, Start(game)));
            rect(canvas, x + 5, y + 7, 300, 294, 0x0e384c);
            rect(canvas, x, y, 300, 294, if hot { WHITE } else { PANEL });
            self.covers.push((x + 14, y + 14, game.cover));
            let ink = if hot { BG } else { WHITE };
            center(canvas, x + 150, y + 164, game.title, 3, ink);
            center(
                canvas,
                x + 150,
                y + 208,
                game.genre,
                2,
                if hot { TILE } else { GOLD },
            );

            center(
                canvas,
                x + 150,
                y + 252,
                &format!("{} CODE / {} GRAPHICS", game.code, game.graphics),
                2,
                ink,
            );
        }
    }

    fn production(&mut self, canvas: &mut Canvas, studio: &Studio) {
        label(canvas, 122, 194, studio.game.title, 4, WHITE);
        label(
            canvas,
            730,
            202,
            &format!("{} / {MAX_WEEKS} WEKEN AF", studio.weeks()),
            2,
            MINT,
        );
        for i in 0..MAX_WEEKS as usize {
            let x = 124 + i * 131;
            rect(
                canvas,
                x,
                252,
                122,
                13,
                if i < studio.weeks() as usize {
                    MINT
                } else {
                    BG
                },
            );
            if i == studio.weeks() as usize {
                rect(
                    canvas,
                    x,
                    252,
                    (122. * studio.progress()) as usize,
                    13,
                    GOLD,
                );
            }
        }

        for (i, task) in Task::ALL.into_iter().enumerate() {
            self.task_card(canvas, studio, i, task);
        }
        self.production_footer(canvas, studio);
    }

    fn task_card(&mut self, canvas: &mut Canvas, studio: &Studio, i: usize, task: Task) {
        let target = task.target(studio.game);
        let x = 113 + i * 316;
        let enabled = studio.can_schedule(task);
        if enabled {
            self.buttons.push((x, 300, 300, 166, Schedule(task)))
        }
        let hot = enabled && self.hover == Some(Schedule(task));
        let ink = if hot {
            BG
        } else if enabled || studio.job() == Some(task) {
            WHITE
        } else {
            GREY
        };
        rect(canvas, x, 306, 300, 166, 0x103953);
        rect(canvas, x, 300, 300, 166, if hot { WHITE } else { PANEL });
        rect(canvas, x, 300, 300, 6, [MINT, GOLD, 0xff85a6][i]);
        center(
            canvas,
            x + 150,
            329,
            if task == Task::Code && studio.owns(Upgrade::Aero) {
                "CODE +25%"
            } else if task == Task::Graphics && studio.owns(Upgrade::Prism) {
                "GRAPHICS 2X"
            } else {
                task.label()
            },
            3,
            ink,
        );
        let w = 244 / target as usize;
        for j in 0..target as usize {
            let segment_x = x + 30 + j * w;
            rect(
                canvas,
                segment_x,
                378,
                w - 5,
                16,
                if j < studio.worked(task) as usize {
                    MINT
                } else {
                    TILE
                },
            );
            if j == studio.worked(task) as usize && studio.job() == Some(task) {
                rect(
                    canvas,
                    segment_x,
                    378,
                    ((w - 5) as f32 * studio.progress()) as usize,
                    16,
                    GOLD,
                );
            }
        }
        let status = if studio.job() == Some(task) {
            "BEZIG...".into()
        } else if studio.worked(task) == target {
            "VOLTOOID".into()
        } else if enabled || studio.job().is_some() {
            format!("1 WEEK / $ {}", task.cost())
        } else {
            "-".into()
        };
        center(canvas, x + 150, 424, &status, 2, ink);
    }

    fn production_footer(&mut self, canvas: &mut Canvas, studio: &Studio) {
        let msg = if self.paused {
            "GEPAUZEERD"
        } else if let Some(task) = studio.job() {
            match task {
                Task::Code => "CODE COMPILEREN...",
                Task::Graphics => "SPRITES TEKENEN...",
                Task::Promotion => "DEMO VERSTUREN...",
            }
        } else if !Task::ALL.into_iter().any(|task| studio.can_schedule(task)) {
            "KLAAR VOOR RELEASE!"
        } else {
            "KIES EEN TAAK VOOR DEZE WEEK"
        };
        label(canvas, 124, 511, msg, 2, WHITE);
        label(
            canvas,
            124,
            555,
            if studio.game == studio.trend() {
                "TREND / +100 VERKOPEN BIJ RELEASE"
            } else {
                "PRIJS / $8 PER GAME"
            },
            2,
            GOLD,
        );
        if studio.can_publish() {
            self.button(canvas, (738, 517, 300), "UITBRENGEN  >", Publish, true)
        } else {
            center(
                canvas,
                874,
                536,
                if studio.job().is_some() {
                    "WERK IN UITVOERING"
                } else {
                    "NA 3 WERKWEKEN"
                },
                2,
                GREY,
            )
        }
    }

    fn report(
        &mut self,
        canvas: &mut Canvas,
        studio: &Studio,
        Release {
            game,
            rating,
            copies,
            profit,
        }: Release,
    ) {
        center(
            canvas,
            580,
            195,
            if !studio.finished() {
                "RELEASE!"
            } else if studio.cash >= GOAL {
                "DOEL GEHAALD!"
            } else {
                "DOEL GEMIST"
            },
            4,
            GOLD,
        );
        rect(canvas, 164, 262, 832, 232, PANEL);
        self.covers.push((200, 294, game.cover));
        center(canvas, 336, 443, game.title, 3, WHITE);
        for (i, row) in [
            format!("REVIEW     {rating}/10"),
            format!("VERKOCHT   {copies}"),
            format!("OMZET      $ {}", copies * SALE_PRICE),
            format!("KOSTEN     $ {}", copies * SALE_PRICE - profit),
            format!("WINST      $ {profit}"),
        ]
        .iter()
        .enumerate()
        {
            label(
                canvas,
                556,
                290 + i * 39,
                row,
                2,
                if i == 4 { MINT } else { WHITE },
            );
        }
        self.button(
            canvas,
            (390, 534, 380),
            if studio.finished() {
                "OPNIEUW SPELEN"
            } else {
                "VOLGEND PROJECT  >"
            },
            NextProject,
            true,
        );
    }
}
