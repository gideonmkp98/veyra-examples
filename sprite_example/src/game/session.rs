use super::{
    storage::{self, Preferences},
    *,
};
use std::path::PathBuf;
use veyra::{
    Key, Scene, SceneAction, SceneStack, Timer, Transition, Ui, WindowConfig, WindowRequests,
};
pub(super) mod panels;
mod profile;
mod debug;
#[cfg(feature = "imgui")]
mod tools;
use panels::Panel;

pub struct Clover {
    scenes: SceneStack<Session>,
    buffer: Canvas,
    debug: veyra::DebugOverlay,
}

struct Session {
    game: Village,
    prefs: Preferences,
    root: PathBuf,
    autosave: Timer,
    requests: WindowRequests,
    toast: Option<(&'static str, Timer)>,
    pending: Option<Timer>,
}

impl Session {
    fn message(&mut self, text: &'static str) {
        self.toast = Some((text, Timer::once(2.5)));
    }
    fn persist(&mut self) {
        self.pending = None;
        if let Err(e) = self.prefs.save(&self.root) {
            eprintln!("Settings: {e}");
            self.message("SETTINGS NOT SAVED");
        }
    }
    fn changed(&mut self) {
        self.pending = Some(Timer::once(0.35));
    }
    fn save(&mut self, slot: usize) -> bool {
        if !self.game.state.started {
            return false;
        }
        match storage::save(&self.root, slot, &self.game.state) {
            Ok(()) => {
                self.message(if slot == 0 { "AUTOSAVED" } else { "GAME SAVED" });
                true
            }
            Err(e) => {
                eprintln!("Save: {e}");
                self.message("SAVE FAILED");
                false
            }
        }
    }
    fn load(&mut self, slot: usize) -> bool {
        match storage::load(&self.root, slot, &mut self.game) {
            Ok(()) => {
                self.autosave.restart();
                self.toast = None;
                true
            }
            Err(e) => {
                eprintln!("Load: {e}");
                self.message("CANNOT LOAD THIS SAVE");
                false
            }
        }
    }
    fn fullscreen(&mut self) {
        let options = &mut self.prefs.options;
        options.fullscreen = !options.fullscreen;
        self.requests.fullscreen = Some(options.fullscreen);
        self.changed();
    }
}

impl Clover {
    pub fn open(
        mut game: Village,
        root: PathBuf,
        fps: Option<Option<u32>>,
    ) -> Result<(Self, WindowConfig), String> {
        let mut prefs = Preferences::load(&root)?;
        if let Some(cap) = fps {
            prefs.options.target_fps = cap;
        }
        prefs.apply(&mut game);
        let config = prefs
            .options
            .window_config("Veyra Engine | Clover Crossing")
            .with_fullscreen_key(None);
        if let Err(e) = game.enable_audio(&prefs.options) {
            eprintln!("Audio unavailable: {e}");
        }
        Ok((Self::new(game, prefs, root), config))
    }

    fn new(game: Village, prefs: Preferences, root: PathBuf) -> Self {
        let mut scenes = SceneStack::new(Session {
            game,
            prefs,
            root,
            autosave: Timer::repeating(60.),
            requests: WindowRequests::default(),
            toast: None,
            pending: None,
        });
        scenes.push(Screen::new(Page::Title));
        Self {
            scenes,
            debug: veyra::DebugOverlay::default(),
            buffer: Canvas::new(renderer::WIDTH, renderer::HEIGHT),
        }
    }
}

impl Drop for Clover {
    fn drop(&mut self) {
        let s = self.scenes.shared_mut();
        if s.pending.is_some() {
            s.persist();
        }
        if s.game.state.started && s.game.state.title.is_none() {
            s.save(0);
        }
    }
}

impl Game for Clover {
    fn profiler(&mut self) -> Option<&mut veyra::Profiler> {
        self.debug.profiler()
    }
    fn frame_limit(&self, configured: Option<u32>) -> Option<u32> {
        self.scenes.shared().game.frame_limit(configured)
    }
    fn window_changed(&mut self, w: u32, h: u32, focused: bool) {
        let game = &mut self.scenes.shared_mut().game;
        game.window_changed(w.max(1), h.max(1), focused);
        let size = (game.frame.width as u32, game.frame.height as u32);
        self.scenes.window_changed(size.0, size.1, focused);
    }
    fn take_window_requests(&mut self) -> WindowRequests {
        std::mem::take(&mut self.scenes.shared_mut().requests)
    }
    fn update(&mut self, dt: f32, input: &Input) {
        self.update_debug(input);
        let s = self.scenes.shared_mut();
        if input.is_key_just_pressed(Key::F11) {
            s.fullscreen();
        }
        if s.pending.as_mut().is_some_and(|t| t.tick(dt) > 0) {
            s.persist();
        }
        if s.toast.as_mut().is_some_and(|(_, t)| t.tick(dt) > 0) {
            s.toast = None;
        }
        self.scenes.update(dt, input);
    }
    fn draw(&mut self, c: &mut Canvas) {
        let game = &mut self.scenes.shared_mut().game;
        game.prepare(c);
        if (self.buffer.width, self.buffer.height) != (game.frame.width, game.frame.height) {
            self.buffer.resize(game.frame.width, game.frame.height);
        }
        self.scenes.draw(&mut self.buffer);
        if let Some((text, _)) = self.scenes.shared().toast {
            let width = text.len() as f32 * 6. + 24.;
            let x = (self.buffer.width as f32 - width) / 2.;
            let y = self.buffer.height as f32 - 23.;
            ui::badge(&mut self.buffer, x, y, width, 18.);
            ui::text(&mut self.buffer, text, x + 12., y + 5., 1., ui::GOLD);
        }
        self.draw_debug();
        self.scenes.shared_mut().game.viewport = Some(renderer::present(&self.buffer, c));
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Title,
    World,
    Pause,
    Options,
    Files,
    Profile,
}

impl Page {
    fn base(s: &State) -> Self {
        if s.title.is_some() {
            Self::Title
        } else if s.paused {
            Self::Pause
        } else {
            Self::World
        }
    }
    fn enter(self) -> SceneAction<Session> {
        SceneAction::replace(Screen::new(self)).with_transition(Transition::fade_in(0.15))
    }
}

struct Screen {
    page: Page,
    panel: Panel,
    profile: Option<profile::Profile>,
}

impl Screen {
    fn new(page: Page) -> Self {
        Self {
            page,
            panel: Panel::new(),
            profile: None,
        }
    }
}

impl Scene<Session> for Screen {
    fn debug_name(&self) -> &str {
        match self.page {
            Page::Title => "Title",
            Page::World => "World",
            Page::Pause => "Pause",
            Page::Options => "Options",
            Page::Files => "Files",
            Page::Profile => "Profile",
        }
    }
    fn on_enter(&mut self, s: &mut Session) {
        if self.page == Page::Profile {
            self.profile = Some(profile::Profile::new(&s.game.state.names));
        }
        if self.page == Page::Files {
            self.panel.refresh(s);
        }
    }
    fn update(&mut self, s: &mut Session, dt: f32, input: &Input) -> SceneAction<Session> {
        if let Some(profile) = &mut self.profile {
            return profile.update(s, dt, input);
        }
        if self.page == Page::Files || self.page == Page::Options {
            return self.panel.update(self.page, s, input);
        }
        let game = &mut s.game;
        let available =
            game.state.performance.is_none() && !game.state.help && !game.state.farm.open();
        if available {
            if let Some(next) = self.panel.shortcuts(game, input) {
                return next.enter();
            }
            if self.page == Page::World && game.state.menu.is_none() {
                let step = i32::from(input.is_key_just_pressed(Key::Equal))
                    - i32::from(input.is_key_just_pressed(Key::Minus));
                if step != 0 {
                    let i = SPEEDS
                        .iter()
                        .position(|&x| x == game.state.clock.speed())
                        .unwrap_or(1);
                    game.state
                        .clock
                        .set_speed(SPEEDS[(i as i32 + step).clamp(0, 3) as usize]);
                }
            }
        }
        let before = game.state.time;
        game.update(dt, input);
        let current = &game.state;
        let page = Page::base(current);
        let prefs = &mut s.prefs;
        if (
            prefs.fps,
            prefs.smooth,
            prefs.run,
            prefs.map,
            prefs.dutch,
            prefs.large_ui,
            prefs.options.target_fps,
        ) != (
            current.show_fps,
            current.smooth_camera,
            current.auto_run,
            current.minimap,
            current.strings.locale() == "nl",
            current.large_ui,
            current.fps_cap,
        ) {
            prefs.capture(current);
            s.changed();
        }
        if (s.game.state.time > before && s.autosave.tick(dt) > 0)
            || (page == Page::Title && self.page == Page::World)
        {
            s.save(0);
        }
        if page != self.page {
            return page.enter();
        }
        SceneAction::stay()
    }
    fn draw(&mut self, s: &Session, c: &mut Canvas) {
        c.pixels.copy_from_slice(&s.game.frame.pixels);
        if let Some(profile) = &mut self.profile {
            profile.draw(c);
        } else {
            self.panel.draw(self.page, s, c);
        }
    }
}

#[cfg(test)]
mod tests;
