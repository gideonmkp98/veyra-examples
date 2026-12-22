use super::*;
use veyra::DebugMode;

impl Clover {
    pub(super) fn update_debug(&mut self, input: &Input) {
        if input.is_key_just_pressed(Key::F6) {
            self.debug.cycle();
        }
        if input.is_key_just_pressed(Key::F9) {
            self.debug.follow();
        }
        let delta = i32::from(input.is_key_just_pressed(Key::F8))
            - i32::from(input.is_key_just_pressed(Key::F7));
        if delta == 0 {
            return;
        }
        let game = &self.scenes.shared().game;
        match self.debug.mode() {
            DebugMode::Sprites => self.debug.step(delta, game.queue.len(), 0),
            DebugMode::Animation => {
                let clip = game.player_clip();
                self.debug
                    .step(delta, clip.len(), game.state.animation.frame_index(clip));
            }
            _ => {}
        }
    }

    pub(super) fn draw_debug(&mut self) {
        let mode = self.debug.mode();
        if mode == DebugMode::Off {
            return;
        }
        let game = &self.scenes.shared().game;
        let c = &mut self.buffer;
        let performance = game.state.performance.is_some();
        match mode {
            DebugMode::Collision if !performance => {
                let mut camera = game.camera;
                camera.snap_to(camera.pixel_offset() + camera.visible_size() * 0.5);
                let tiles = &game.world.tiles;
                if let Some(area) = camera.visible_cells(tiles) {
                    for y in area.y..area.y + area.height {
                        for x in area.x..area.x + area.width {
                            if tiles.get(x, y) == Some(&Ground::Water) {
                                c.debug_rect(&camera, tiles.cell_rect(x, y), Color::CYAN);
                            }
                        }
                    }
                }
                for &bounds in &game.world.obstacles {
                    c.debug_rect(&camera, bounds, Color::RED);
                }
                let feet = crate::world::feet(Vec2::new(game.state.x, game.state.y));
                c.debug_rect(&camera, feet, Color::GREEN);
            }
            DebugMode::Sprites => {
                let offset = if performance {
                    Vec2::ZERO
                } else {
                    game.camera.pixel_offset()
                };
                self.debug
                    .draw_sprites(c, &game.catalog.store, &game.queue, offset);
            }
            DebugMode::Animation => self.debug.draw_animation(
                c,
                &game.catalog.store,
                game.player_clip(),
                &game.state.animation,
            ),
            _ => {}
        }
        self.debug
            .draw_stats(c, self.scenes.active_name().unwrap_or("-"));
        let hint = match mode {
            DebugMode::Sprites => "F7/F8 DRAW ORDER",
            DebugMode::Animation => "F7/F8 FRAME   F9 LIVE",
            DebugMode::Collision if performance => "NO WORLD IN BENCHMARK",
            DebugMode::Collision => "FEET / SOLIDS / WATER",
            _ => "PROFILER",
        };
        let y = c.height as f32 - 15.;
        c.fill_rect(4., y, 204., 14., Color::BLACK.with_alpha(225));
        ui::text(c, &format!("F6 NEXT   {hint}"), 8., y + 3., 1., ui::GOLD);
    }
}
