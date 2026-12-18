use super::*;
impl Desktop {
    pub(super) fn button(
        &mut self,
        canvas: &mut Canvas,
        pos: (usize, usize, usize),
        title: &str,
        a: Action,
        selected: bool,
    ) {
        let (x, y, w) = pos;
        self.buttons.push((x, y, w, 42, a));
        let hot = self.hover == Some(a);
        rect(canvas, x, y + 4, w, 42, 0x0c152a);
        rect(
            canvas,
            x,
            y,
            w,
            42,
            if hot {
                WHITE
            } else if selected {
                MINT
            } else {
                TILE
            },
        );
        label(
            canvas,
            x + (w - title.len() * 12) / 2,
            y + 14,
            title,
            2,
            if hot || selected { BG } else { WHITE },
        );
    }

    pub(super) fn bar(&mut self, canvas: &mut Canvas, studio: &Studio) {
        rect(canvas, 0, 650, W, 70, 0x101a32);
        self.button(canvas, (16, 665, 92), "MENU", Go(Menu), false);
        self.button(
            canvas,
            (120, 665, 124),
            if self.screen == Computer {
                "KANTOOR"
            } else {
                "PC"
            },
            Go(if self.screen == Computer {
                Office
            } else {
                Computer
            }),
            false,
        );
        let msg = if self.paused {
            "GEPAUZEERD".into()
        } else if let Some(task) = studio.job() {
            format!(
                "{} / DAG {} VAN 7",
                task.label(),
                1 + (studio.progress() * 7.) as i32
            )
        } else if studio.phase == Phase::Work {
            "KIES EEN TAAK".into()
        } else {
            "GEEN ACTIEVE TAAK".into()
        };
        label(canvas, 268, 668, &msg, 2, WHITE);
        rect(canvas, 268, 693, 290, 8, TILE);
        rect(
            canvas,
            268,
            693,
            (290. * studio.progress()) as usize,
            8,
            MINT,
        );
        if studio.job().is_some() {
            self.button(canvas, (584, 665, 128), "ANNULEER", Cancel, false)
        }
        self.button(
            canvas,
            (734, 665, 124),
            if self.paused { "HERVAT" } else { "PAUZE" },
            Pause,
            self.paused,
        );
        for (i, v) in SPEED.iter().enumerate() {
            self.button(
                canvas,
                (870 + i * 92, 665, 82),
                &format!("{v}X"),
                Speed(i),
                !self.paused && self.speed == i,
            )
        }
    }

    pub(super) fn benchmark(
        &mut self,
        canvas: &mut Canvas,
        t: f32,
        stats: &performance::FrameStats,
    ) {
        canvas.clear(veyra::Color::hex(BG));
        for i in 0..self.count {
            let phase = i as f32;
            let x = 20
                + ((phase * 0.618034 + t * 0.11).rem_euclid(2.) - 1.)
                    .abs()
                    .mul_add(1094., 0.) as usize;
            let y =
                116 + (((phase * 0.414214 + t * 0.07).rem_euclid(2.) - 1.).abs() * 480.) as usize;
            rect(canvas, x, y, 22, 22, [MINT, GOLD, 0x839aff][i % 3]);
            rect(canvas, x + 4, y, 14, 8, TILE);
            rect(canvas, x + 12, y + 1, 3, 6, WHITE);
            rect(canvas, x + 4, y + 12, 14, 10, WHITE);
            rect(canvas, x + 6, y + 15, 9, 2, TILE);
        }
        rect(canvas, 0, 0, W, 92, PANEL);
        label(canvas, 26, 22, "PERFORMANCE", 3, MINT);
        label(canvas, 26, 60, &format!("{} SPRITES", self.count), 2, WHITE);
        label(canvas, 458, 36, &stats.label(), 2, GOLD);
        self.button(canvas, (1010, 24, 124), "MENU", Go(Menu), false);
        label(
            canvas,
            30,
            670,
            "PIJLEN / 100    SHIFT / 1000    OMHOOG / OMLAAG / 1",
            2,
            GREY,
        );
        for (i, n) in [-1000, -100, 100, 1000].into_iter().enumerate() {
            self.button(
                canvas,
                (682 + i * 116, 658, 108),
                &format!("{n:+}"),
                Load(n),
                false,
            )
        }
    }
}
