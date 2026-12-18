use crate::{
    catalog::Catalog,
    game::Controls,
    graphics::renderer::{self, Draw},
    ui,
};
use veyra::{Canvas, Color, Rect, Vec2};

const LIMIT: i32 = 20_000;

pub(crate) struct Performance {
    pub count: usize,
    time: f32,
}

impl Performance {
    pub fn new() -> Self {
        Self {
            count: 500,
            time: 0.,
        }
    }

    pub fn tick(&mut self, dt: f32, c: &Controls) {
        let step = if c.run { 1000 } else { 100 };
        let next = (self.count as i32 + c.adjust * step - c.select).clamp(0, LIMIT) as usize;
        if next != self.count {
            self.count = next;
            self.time = 0.;
        }
        self.time += dt.clamp(0., 0.1);
    }

    pub fn render(
        &self,
        frame: &mut Canvas,
        assets: &Catalog,
        queue: &mut Vec<Draw>,
        fps: f32,
        cap: Option<u32>,
    ) {
        let size = Vec2::new(frame.width as f32, frame.height as f32);
        let area = Rect::new(26., 96., size.x - 52., size.y - 146.);
        queue.clear();
        // Fixed phases make workloads comparable without allocating per-sprite state.
        for i in 0..self.count {
            let phase = i as f32;
            let x = (phase * 0.618034 + self.time * 0.11).rem_euclid(2.);
            let y = (phase * 0.414214 + self.time * 0.07).rem_euclid(2.);
            let pos = area.pos() + Vec2::new((x - 1.).abs() * area.w, (y - 1.).abs() * area.h);
            let clip = match i % 3 {
                0 => &assets.slime,
                1 => &assets.sheep,
                _ => &assets.pig,
            };
            queue.push(Draw {
                sprite: clip.sample(self.time + (phase % 17.) * 0.1),
                x: pos.x,
                y: pos.y,
                depth: pos.y,
                flip: x < 1.,
            });
        }
        renderer::draw_sorted(frame, &assets.store, queue, (0, 0));
        let header = Rect::new(8., 8., size.x - 16., 54.);
        frame.fill_bounds(header, ui::DARK.with_alpha(245));
        frame.stroke_bounds(header, 1., ui::GOLD);
        let cap = cap.map_or_else(|| "UNCAPPED".to_owned(), |n| format!("CAP {n}"));
        let timing = if fps > 0. {
            format!("{fps:.1} FPS    {:.2} MS", 1000. / fps)
        } else {
            "SAMPLING".to_owned()
        };
        ui::text(frame, "SPRITE PERFORMANCE", 20., 17., 1., ui::GOLD);
        ui::text(frame, &cap, size.x - 90., 17., 1., ui::CREAM);
        ui::text(
            frame,
            &format!("{} SPRITES", self.count),
            20.,
            35.,
            2.,
            Color::WHITE,
        );
        ui::text(frame, &timing, size.x - 266., 35., 2., ui::GOLD);
        let x = (size.x - 454.) * 0.5;
        ui::badge(frame, x, size.y - 32., 454., 23.);
        ui::text(
            frame,
            "LEFT RIGHT / 100    SHIFT / 1000    DOWN UP / 1    TAB / MENU",
            x + 44.,
            size.y - 24.,
            1.,
            ui::CREAM,
        );
    }
}
