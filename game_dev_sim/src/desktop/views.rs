use super::*;
use crate::art::center;
impl Desktop {
    pub(super) fn playfield(
        &mut self,
        canvas: &mut Canvas,
        studio: &Studio,
        t: f32,
        stats: &performance::FrameStats,
    ) {
        if self.screen == Menu {
            for (dy, col) in [(9, 0x141832), (5, 0x318e90), (0, MINT)] {
                center(canvas, 580, 22 + dy, "BYTE CLUB", 10, col);
            }
            center(canvas, 580, 116, "G A M E   D E V   S I M", 2, WHITE);
            let cap = self
                .limit
                .map_or_else(|| "MAX: VRIJ".to_owned(), |fps| format!("MAX: {fps} FPS"));
            for (i, (title, action)) in [
                (
                    if self.resume.is_some() {
                        "VERDER SPELEN"
                    } else {
                        "STUDIO STARTEN"
                    },
                    Resume,
                ),
                ("HANDLEIDING", Go(Help)),
                ("PERFORMANCE", Go(Performance)),
                (cap.as_str(), CycleLimit),
                (
                    if self.show_stats {
                        "FPS: AAN"
                    } else {
                        "FPS: UIT"
                    },
                    Stats,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(canvas, (40 + i * 218, 594, 208), title, action, i == 0);
            }
            center(
                canvas,
                580,
                672,
                if self.resume.is_some() {
                    "GEPAUZEERD   /   ENTER OM VERDER TE SPELEN"
                } else {
                    "ENTER / START     F11 / VOLLEDIG SCHERM"
                },
                2,
                GREY,
            );
            return;
        }
        if self.screen == Help {
            rect(canvas, 206, 82, 748, 560, BG);
            center(canvas, 580, 128, "JE EERSTE RELEASE", 4, GOLD);
            for (i, name) in [
                "HAAL $8000 MET DRIE GAMES.",
                "KLIK OP DE MONITOR EN KIES EEN HOES.",
                "PLAN 3 TOT 7 WEKEN. CODE EN GRAPHICS",
                "BEPALEN JE SCORE. PROMOTIE TREKT KOPERS.",
                "BRENG JE GAME UIT TIJDENS EEN TREND",
                "VOOR 100 EXTRA VERKOPEN.",
                "E / COMPUTER     P / PAUZE     1 2 3 / TEMPO",
                "TAB / MENU     F3 / FPS     F11 / SCHERM",
            ]
            .iter()
            .enumerate()
            {
                center(
                    canvas,
                    580,
                    210 + i * 40,
                    name,
                    2,
                    if i > 5 { MINT } else { WHITE },
                );
            }
            self.button(canvas, (430, 560, 300), "TERUG NAAR MENU", Go(Menu), true);
            return;
        }
        rect(canvas, 0, 0, W, 58, 0x101a32);
        label(canvas, 24, 18, "BYTE CLUB", 3, MINT);
        for (x, name, col) in [
            (246, format!("WEEK {:02}", studio.week), WHITE),
            (411, format!("TREND / {}", studio.trend().genre), GOLD),
            (682, format!("FANS {}", studio.fans), GREY),
            (
                848,
                format!("GAMES {}/{RELEASE_LIMIT}", studio.history.len()),
                WHITE,
            ),
            (1012, format!("$ {}", studio.cash), MINT),
        ] {
            label(canvas, x, 22, &name, 2, col);
        }
        if self.screen == Office {
            self.office(canvas, studio, t)
        } else {
            rect(canvas, 78, 94, 1014, 538, 0x0b1023);
            rect(canvas, 72, 86, 1016, 538, 0x9caec6);
            rect(canvas, 78, 92, 1004, 526, 0x12596a);
            rect(canvas, 78, 92, 1004, 64, 0x1b2b4d);
            label(canvas, 98, 116, "BYTE OS 98", 2, GOLD);
            for (i, (page, name)) in [
                (Page::Projects, "STUDIO"),
                (Page::Market, "MARKT"),
                (Page::Accounts, "BOEKHOUDING"),
                (Page::Shop, "WINKEL"),
            ]
            .into_iter()
            .enumerate()
            {
                self.button(
                    canvas,
                    (258 + i * 182, 101, 172),
                    name,
                    Tab(page),
                    self.page == page,
                )
            }
            self.button(canvas, (1014, 101, 52), "X", Go(Office), false);
            if self.page != Page::Projects {
                rect(canvas, 245, 200, 684, 390, 0x103953);
                rect(canvas, 238, 193, 684, 390, 0xe3e9ec);
                rect(canvas, 238, 193, 684, 63, 0x244566);
            }
            self.draw_page(canvas, studio);
        }
        self.bar(canvas, studio);
        if self.show_stats {
            rect(canvas, 0, 58, 474, 24, BG);
            label(canvas, 12, 63, &stats.label(), 2, WHITE)
        }
    }

    fn office(&mut self, canvas: &mut Canvas, studio: &Studio, t: f32) {
        for i in 0..3 {
            let d = (t * 13. + i as f32 * 6.) % 18.;
            rect(
                canvas,
                565 + (d * 0.4).sin().mul_add(2., 2.) as usize,
                339 - d as usize,
                2,
                3,
                WHITE,
            );
        }
        if studio.job().is_some() && !studio.owns(Upgrade::Prism) {
            for i in 0..4 {
                rect(
                    canvas,
                    614,
                    325 + i * 3,
                    3 + (i * 5 + (studio.progress() * 100.) as usize) % 10,
                    1,
                    0x236368,
                );
            }
        }
        for (x, y, w, h, action, name) in [
            (530, 156, 76, 125, Tab(Page::Accounts), "BOEKHOUDING"),
            (
                714,
                204,
                53,
                60,
                Pause,
                if self.paused { "HERVAT" } else { "PAUZE" },
            ),
            (675, 365, 50, 42, Tab(Page::Market), "MARKT"),
            if studio.owns(Upgrade::Prism) {
                (585, 272, 99, 94, Go(Computer), "PRISM 24 / E")
            } else {
                (591, 293, 82, 83, Go(Computer), "COMPUTER / E")
            },
            (615, 409, 65, 68, Tab(Page::Shop), "WINKEL"),
        ] {
            self.buttons.push((x, y, w, h, action));
            let hot = self.hover == Some(action);
            let mid = x + w / 2;
            let top = y - 8 - (t * 3. + x as f32).sin().mul_add(3., 3.) as usize;
            let color = if hot {
                WHITE
            } else if action == Go(Computer) {
                GOLD
            } else {
                MINT
            };
            for row in 0..6 {
                rect(canvas, mid - 6 + row, top + row, 13 - 2 * row, 1, color);
            }
            if hot || (action == Go(Computer) && self.hover.is_none() && studio.job().is_none()) {
                let width = name.len() * 12 + 26;
                rect(canvas, mid - width / 2, top - 34, width, 30, color);
                center(canvas, mid, top - 26, name, 2, BG);
            }
        }
        let task = match studio.phase {
            Phase::Pitch => "KIES EEN GAME",
            Phase::Work if studio.job().is_some() => "IN PRODUCTIE",
            Phase::Work if studio.can_publish() => "RELEASE MOGELIJK",
            Phase::Work => "PLAN JE WEEK",
            Phase::Report(_) => "BEKIJK JE REVIEW",
        };
        self.button(canvas, (26, 578, 244), task, Tab(Page::Projects), true);
        self.button(canvas, (928, 578, 206), "PC WINKEL", Tab(Page::Shop), false);
    }
}
