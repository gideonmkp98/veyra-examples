use super::*;
use std::time::Duration;
use veyra::{
    Profiler,
    devtools::{Gui, Panels, game_input},
    imgui::{Condition, Ui},
};

struct Instrumented {
    game: Clover,
    gui: Option<Gui>,
    panels: Panels,
    profiler: Profiler,
    size: [usize; 2],
    free_camera: bool,
    exit: bool,
}

impl Clover {
    pub fn with_tools(self) -> impl Game {
        Instrumented::new(self)
    }
}

impl Instrumented {
    fn toggle(&mut self) {
        if self.gui.is_some() {
            self.gui = None;
            self.free_camera = false;
        } else {
            self.gui = Some(Gui::default());
            self.profiler.clear();
        }
    }

    fn new(game: Clover) -> Self {
        let mut panels = Panels::default();
        panels.log("Commands: help, pos, fps, guide");
        Instrumented {
            game,
            gui: None,
            panels,
            profiler: Profiler::default(),
            size: [480, 320],
            free_camera: false,
            exit: false,
        }
    }
}

impl Game for Instrumented {
    fn profiler(&mut self) -> Option<&mut Profiler> {
        self.game
            .profiler()
            .or_else(|| self.gui.as_ref().map(|_| &mut self.profiler))
    }
    fn window_changed(&mut self, w: u32, h: u32, focused: bool) {
        self.size = [w as usize, h as usize];
        self.game.window_changed(w, h, focused);
    }
    fn take_window_requests(&mut self) -> WindowRequests {
        self.game.take_window_requests()
    }
    fn frame_limit(&self, limit: Option<u32>) -> Option<u32> {
        self.game.frame_limit(limit)
    }
    fn exit_requested(&self) -> bool {
        self.exit || self.game.exit_requested()
    }
    fn update(&mut self, dt: f32, input: &Input) {
        if input.is_key_just_pressed(Key::F10) {
            self.toggle();
        }
        let Some(gui) = &mut self.gui else {
            self.exit = input.is_key_just_pressed(Key::Escape);
            self.game.update(dt, input);
            return;
        };
        let ui = gui.begin(input, Duration::from_secs_f32(dt), self.size);
        let filtered = game_input(input, ui.io());
        self.exit = filtered.is_key_just_pressed(Key::Escape);
        let center = self.game.scenes.shared().game.camera.center();
        self.game.update(dt, &filtered);
        if self.free_camera {
            self.game.scenes.shared_mut().game.camera.snap_to(center);
        }
        let [w, h] = ui.io().display_size;
        ui.window("Veyra | F10")
            .position([12., 12.], Condition::FirstUseEver)
            .size(
                [(w - 24.).clamp(200., 450.), (h - 24.).clamp(180., 510.)],
                Condition::FirstUseEver,
            )
            .build(|| {
                let Some(_bar) = ui.tab_bar("Tools") else {
                    return;
                };
                let panels = &mut self.panels;
                let scenes = &mut self.game.scenes;
                if let Some(_tab) = ui.tab_item("Scene") {
                    let game = &scenes.shared().game;
                    panels.scene(
                        ui,
                        scenes.active_name().unwrap_or("-"),
                        scenes.len(),
                        game.world.props.len() + 1,
                    );
                    ui.text(format!("Sprites in last draw: {}", game.queue.len()));
                    ui.text(format!(
                        "Obstacles: {}   Textures: {}",
                        game.world.obstacles.len(),
                        game.catalog.store.len()
                    ));
                }
                let game = &mut scenes.shared_mut().game;
                if let Some(_tab) = ui.tab_item("Objects") {
                    objects(ui, panels, game);
                }
                if let Some(_tab) = ui.tab_item("Assets") {
                    panels.assets(ui, &game.catalog.store);
                }
                if let Some(_tab) = ui.tab_item("Animation") {
                    ui.text(format!("Player clip {}", game.state.clip));
                    panels.animation(ui, &game.catalog.store, game.player_clip());
                }
                if let Some(_tab) = ui.tab_item("Camera") {
                    ui.checkbox("Smooth follow", &mut game.state.smooth_camera);
                    ui.checkbox("Free camera", &mut self.free_camera);
                    if self.free_camera {
                        panels.camera(ui, &mut game.camera, false);
                    }
                }
                if let Some(_tab) = ui.tab_item("Profiler") {
                    panels.profiler(ui, self.game.debug.profiler().unwrap_or(&mut self.profiler));
                }
                if let Some(_tab) = ui.tab_item("Console")
                    && let Some(cmd) = panels.console(ui)
                {
                    let s = &mut game.state;
                    match cmd.as_str() {
                        "help" => panels
                            .log("pos = player position, fps = toggle FPS, guide = toggle trail"),
                        "pos" => panels.log(format!("Player: {:.1}, {:.1}", s.x, s.y)),
                        "fps" => {
                            s.show_fps = !s.show_fps;
                            panels.log(format!("FPS: {}", s.show_fps));
                        }
                        "guide" => {
                            s.guide = !s.guide;
                            panels.log(format!("Guide: {}", s.guide));
                        }
                        _ => panels.log("Unknown command. Type help."),
                    }
                }
            });
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        self.game.draw(canvas);
        if let Some(gui) = &mut self.gui {
            gui.render(canvas, Some(&self.game.scenes.shared().game.catalog.store));
        }
    }
}

fn objects(ui: &Ui, panels: &mut Panels, game: &mut Village) {
    let mut names = vec!["Player".to_owned()];
    names.extend((0..game.world.props.len()).map(|i| format!("Prop {i}")));
    let labels: Vec<_> = names.iter().map(String::as_str).collect();
    panels.object(ui, &labels, |i, ui| {
        if i == 0 {
            let s = &mut game.state;
            let mut pos = [s.x, s.y];
            if ui.input_float2("Position", &mut pos).build()
                && pos.iter().all(|v| v.is_finite())
                && game.world.can_stand(pos[0], pos[1])
            {
                [s.x, s.y] = pos;
                game.trail.clear();
            }
            ui.checkbox("Auto run", &mut s.auto_run);
            ui.checkbox("Minimap", &mut s.minimap);
            ui.checkbox("Guide", &mut s.guide);
            ui.text_wrapped("Position changes affect the game and can be saved.");
        } else {
            let prop = &game.world.props[i - 1];
            ui.text(format!("Position: {}, {}", prop.x, prop.y));
            ui.text(format!("Region: {:?}", prop.sprite.region));
        }
    });
}

#[test]
fn tools_open_draw_close_and_reopen() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites");
    let game = Clover::new(
        Village::load(&path).unwrap(),
        Preferences::default(),
        std::env::temp_dir(),
    );
    let mut app = Instrumented::new(game);
    let mut canvas = Canvas::new(960, 640);
    app.window_changed(960, 640, true);
    assert!(app.profiler().is_none());
    for _ in 0..2 {
        app.toggle();
        assert!(app.profiler().is_some());
        app.update(0.016, &Input::new());
        app.draw(&mut canvas);
        let mut base = Canvas::new(960, 640);
        app.game.draw(&mut base);
        assert!(canvas.pixels != base.pixels);
        app.toggle();
        assert!(app.profiler().is_none());
        app.draw(&mut canvas);
        assert!(canvas.pixels == base.pixels);
    }
}
