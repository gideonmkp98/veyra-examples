use crate::{catalog::Catalog, game::Controls, ui};
use veyra::{Canvas, Color, Rect, RenderQueue, Renderer, SpriteDraw, SpriteView, Vec2};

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
        queue: &mut RenderQueue,
        stats: &veyra::FrameStats,
        cap: Option<u32>,
    ) {
        let size = Vec2::new(frame.width as f32, frame.height as f32);
        let area = Rect::new(26., 96., size.x - 52., size.y - 146.);
        let commands = queue.begin();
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
            commands.push(
                SpriteDraw::new(clip.sample(self.time + (phase % 17.) * 0.1), pos)
                    .with_flip_x(x < 1.),
            );
        }
        frame.render_sprites(
            &assets.store,
            queue.sorted(),
            SpriteView::Offset(Vec2::ZERO),
        );
        let header = Rect::new(8., 8., size.x - 16., 54.);
        frame.fill_bounds(header, ui::DARK.with_alpha(245));
        frame.stroke_bounds(header, 1., ui::GOLD);
        let cap = cap.map_or_else(|| "UNCAPPED".to_owned(), |n| format!("CAP {n}"));
        let timing = if let (Some(fps), Some(ms)) = (stats.fps(), stats.frame_ms()) {
            format!("{fps:.1} FPS    {ms:.2} MS")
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
