mod effects;
mod menus;
mod session;
mod storage;
pub use session::Clover;
use veyra::{GameTime, RenderQueue, Renderer, SimClock, SpriteView};
const SPEEDS: [f32; 4] = [0.5, 1., 2., 4.];
use crate::controls;
use crate::soundtrack::{Cue, Soundtrack};
use crate::{
    catalog::Catalog,
    farm::{Farm, SHOP},
    graphics::renderer,
    navigation::Navigation,
    performance::Performance,
    ui,
    world::{Ground, PIER, World},
};
use std::{path::Path, time::Instant};
use veyra::{
    Animator, Camera2D, Canvas, Circle, Color, Game, Input, InputMap, PixelViewport, SpriteDraw,
    Vec2,
};
const SETTINGS: usize = 7;
const FPS_LIMITS: [Option<u32>; 8] = [
    Some(30),
    Some(60),
    Some(90),
    Some(120),
    Some(144),
    Some(165),
    Some(240),
    None,
];

const CRYSTALS: [(f32, f32); 3] = [(432., 432.), (656., 320.), (280., 528.)];
#[derive(Default)]
pub struct Controls {
    pub x: f32,
    pub y: f32,
    pub run: bool,
    pub interact: bool,
    pub map: bool,
    pub help: bool,
    pub pause: bool,
    pub settings: bool,
    pub select: i32,
    pub adjust: i32,
    pub toggle: bool,
    pub guide: bool,
    pub confirm: bool,
    pub menu: bool,
    pub mine: bool,
    pub inventory: bool,
    pub seed: Option<usize>,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Names {
    player: String,
    farm: String,
}
impl Default for Names {
    fn default() -> Self {
        Self {
            player: "Robin".into(),
            farm: "Clover Farm".into(),
        }
    }
}

pub struct State {
    names: Names,
    pub x: f32,
    pub y: f32,
    pub time: f32,
    clock: SimClock,
    calendar: GameTime,
    pub animation: Animator,
    pub clip: usize,
    pub flip: bool,
    pub title: Option<usize>,
    started: bool,
    performance: Option<Performance>,
    cue: Option<Cue>,
    sparks: veyra::ParticleEmitter,
    strings: veyra::Localization,
    large_ui: bool,
    caught: usize,
    farm: Farm,
    // Seconds until a bite, then a short negative interval to reel in.
    bite: Option<f32>,
    mined: [bool; CRYSTALS.len()],
    mining: Option<usize>,
    pub gathered: Vec<bool>,
    pub complete: bool,
    chest_animation: Animator,
    pub minimap: bool,
    pub help: bool,
    pub paused: bool,
    pub menu: Option<usize>,
    pub show_fps: bool,
    pub fps_cap: Option<u32>,
    pub smooth_camera: bool,
    pub auto_run: bool,
    pub guide: bool,
    pub notice: &'static str,
    pub notice_time: f32,
}
impl State {
    pub fn new(count: usize) -> Self {
        Self {
            names: Names::default(),
            x: 480.,
            y: 384.,
            time: 0.,
            clock: SimClock::new(),
            calendar: {
                let mut time = GameTime::new(240.).unwrap();
                time.set_time(1, 8, 0).unwrap();
                time
            },
            animation: Animator::new(),
            clip: 0,
            flip: false,
            title: None,
            started: false,
            performance: None,
            cue: None,
            sparks: effects::sparks(),
            strings: menus::translations(),
            large_ui: false,
            caught: 0,
            farm: Farm::new(),
            bite: None,
            mined: [false; CRYSTALS.len()],
            mining: None,
            gathered: vec![false; count],
            complete: false,
            chest_animation: Animator::new(),
            minimap: false,
            help: false,
            paused: false,
            menu: None,
            show_fps: true,
            fps_cap: Some(60),
            smooth_camera: true,
            auto_run: false,
            guide: false,
            notice: "GATHER 6 HERBS FOR THE VILLAGE",
            notice_time: 3.,
        }
    }
    pub fn count(&self) -> usize {
        self.gathered.iter().filter(|v| **v).count()
    }
    fn camera_target(&self) -> Vec2 {
        Vec2::new(self.x, self.y - 32.)
    }
    pub fn near(&self, pos: (f32, f32), distance: f32) -> bool {
        Circle::new(Vec2::new(self.x, self.y), distance).contains(Vec2::new(pos.0, pos.1))
    }
    fn nearby_crystal(&self) -> Option<usize> {
        CRYSTALS
            .iter()
            .enumerate()
            .position(|(i, &pos)| !self.mined[i] && self.near(pos, 26.))
    }
    pub fn hint(&self, w: &World) -> &'static str {
        if self.mining.is_some() {
            return "MINING CRYSTAL";
        }
        if self.nearby_crystal().is_some() {
            return "F / MINE CRYSTAL";
        }
        if let Some(wait) = self.bite {
            return if wait > 0. {
                "WAIT FOR A BITE"
            } else {
                "E / REEL IN NOW"
            };
        }
        if self.near(PIER, 22.) {
            return "E / CAST LINE";
        }
        if let Some(hint) = self.farm.hint(Vec2::new(self.x, self.y)) {
            return hint;
        }
        if self.complete {
            return "";
        }
        if self.near(w.chest, 27.) {
            if self.count() == w.herbs.len() {
                "E / DELIVER HERBS"
            } else {
                ""
            }
        } else if w
            .herbs
            .iter()
            .enumerate()
            .any(|(i, &p)| !self.gathered[i] && self.near(p, 24.))
        {
            "E / GATHER WILD HERB"
        } else {
            ""
        }
    }
    pub fn tick(&mut self, dt: f32, c: Controls, w: &World) {
        self.cue = None;
        if self.farm.open() {
            self.farm.panel_input(&c);
            return;
        }
        if let Some(test) = &mut self.performance {
            if c.menu {
                self.performance = None;
            } else {
                test.tick(dt, &c);
            }
            return;
        }
        if c.menu {
            if self.menu.take().is_some() || self.help || self.paused {
                self.help = false;
                self.paused = false;
            } else if self.title.is_some() && self.started {
                self.title = None;
            } else {
                self.title = Some(0);
            }
            return;
        }
        if let Some(row) = self.title
            && self.menu.is_none()
            && !self.help
        {
            let row = (row as i32 + c.select).rem_euclid(4) as usize;
            self.title = Some(row);
            if c.confirm {
                match row {
                    0 => {
                        self.started = true;
                        self.title = None;
                    }
                    1 => self.menu = Some(0),
                    2 => self.help = true,
                    _ => self.performance = Some(Performance::new()),
                }
            } else if c.settings {
                self.menu = Some(0);
            } else if c.help {
                self.help = true;
            }
            return;
        }
        if self.title.is_some() && self.help {
            if c.help || c.confirm {
                self.help = false;
            }
            return;
        }
        if c.settings {
            self.menu = if self.menu.is_some() { None } else { Some(0) };
            return;
        }
        if let Some(row) = self.menu {
            let row = (row as i32 + c.select).rem_euclid(SETTINGS as i32) as usize;
            self.menu = Some(row);
            if c.toggle {
                match row {
                    0 => self.show_fps = !self.show_fps,
                    1 => self.smooth_camera = !self.smooth_camera,
                    2 => self.auto_run = !self.auto_run,
                    3 => self.minimap = !self.minimap,
                    4 => {
                        let next = if self.strings.locale() == "nl" {
                            "en"
                        } else {
                            "nl"
                        };
                        self.strings.set_locale(next);
                    }
                    5 => self.large_ui = !self.large_ui,
                    _ => {
                        let cap = self.fps_cap.unwrap_or(u32::MAX);
                        self.fps_cap = if c.adjust < 0 {
                            FPS_LIMITS
                                .into_iter()
                                .rev()
                                .find(|n| n.unwrap_or(u32::MAX) < cap)
                                .unwrap_or(None)
                        } else {
                            FPS_LIMITS
                                .into_iter()
                                .find(|n| n.unwrap_or(u32::MAX) > cap)
                                .unwrap_or(FPS_LIMITS[0])
                        };
                    }
                }
            }
            return;
        }
        if c.help {
            self.help = !self.help;
            return;
        }
        if c.pause {
            self.paused = !self.paused;
            return;
        }
        if c.map {
            self.minimap = !self.minimap;
        }
        if self.help || self.paused {
            return;
        }
        if c.inventory && self.bite.is_none() && self.mining.is_none() {
            self.farm.inventory();
            return;
        }
        if let Some(seed) = c.seed {
            self.farm.select(seed);
        }
        if c.guide && !self.complete {
            self.guide = !self.guide;
            self.notice = if self.guide {
                "FOLLOW THE FIREFLIES"
            } else {
                "TRAIL OFF"
            };
            self.notice_time = 1.5;
        }
        let dt = if dt.is_finite() {
            dt.clamp(0., 0.1)
        } else {
            0.
        };
        self.time += dt;
        self.sparks.update(dt);
        self.clock.update(dt);
        self.calendar.update(self.clock.delta());
        self.farm.grow(self.clock.delta());
        self.notice_time = (self.notice_time - dt).max(0.);
        if self.complete {
            self.chest_animation.update(dt);
        }
        if let Some(wait) = self.bite {
            let remaining = wait - dt;
            self.bite = Some(remaining);
            if c.interact || remaining < -1. {
                self.bite = None;
                self.notice = if remaining < -1. {
                    "IT GOT AWAY"
                } else if remaining > 0. {
                    "TOO SOON"
                } else {
                    self.collect(Cue::Fish, (PIER.0, PIER.1 + 23.));
                    self.caught += 1;
                    self.farm.fish += 1;
                    if self.caught == 4 {
                        "ALL FOUR FISH / MASTER ANGLER"
                    } else {
                        "FISH CAUGHT"
                    }
                };
                self.notice_time = 1.6;
            }
            return;
        }
        if c.interact && self.near(PIER, 22.) {
            self.clip = 0;
            self.flip = false;
            self.animation.restart();
            self.bite = Some(1.2 + (self.time * 2.).sin().abs() * 1.3);
            self.notice_time = 0.;
            return;
        }
        if let Some(i) = self.mining {
            self.animation.update(dt);
            if self.animation.elapsed() >= w.mining_duration {
                self.collect(Cue::Crystal, CRYSTALS[i]);
                self.mined[i] = true;
                self.farm.crystals += 1;
                self.mining = None;
                self.animation.restart();
                self.notice = if self.mined.iter().all(|&done| done) {
                    "ALL CRYSTALS FOUND / MASTER MINER"
                } else {
                    "BLUE CRYSTAL COLLECTED"
                };
                self.notice_time = 3.;
            }
            return;
        }
        if c.mine {
            if let Some(i) = self.nearby_crystal() {
                let (x, y) = CRYSTALS[i];
                let (dx, dy) = (x - self.x, y - self.y);
                self.flip = dx.abs() > dy.abs() && dx < 0.;
                self.clip = if dx.abs() > dy.abs() {
                    2
                } else if dy < 0. {
                    1
                } else {
                    0
                };
                self.mining = Some(i);
                self.animation.restart();
                self.notice_time = 0.;
                return;
            }
            self.notice = "LOOK FOR BLUE CRYSTALS ON THE MAP / M";
            self.notice_time = 1.5;
        }
        let direction = Vec2::new(c.x, c.y);
        let run = c.run || self.auto_run;
        let speed = if run { 112. } else { 66. };
        let delta = direction / direction.length().max(1.) * speed * dt;
        let result = w.move_player(Vec2::new(self.x, self.y), delta);
        let center = result.center();
        self.x = center.x;
        self.y = center.y;
        let moving = result.applied.length_squared() > 0.0001;
        let direction = if moving {
            if c.x.abs() > c.y.abs() {
                self.flip = c.x < 0.;
                2
            } else {
                self.flip = false;
                if c.y < 0. { 1 } else { 0 }
            }
        } else {
            self.clip % 3
        };
        let clip = (if moving { if run { 6 } else { 3 } } else { 0 }) + direction;
        if self.clip != clip {
            self.animation.restart();
            self.clip = clip;
        }
        self.animation.update(dt);
        if c.interact
            && let Some(message) = self.farm.interact(Vec2::new(self.x, self.y))
        {
            self.notice = message;
            self.notice_time = if message.is_empty() { 0. } else { 1. };
            return;
        }
        if c.interact && !self.complete {
            if let Some(i) = w
                .herbs
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.gathered[*i])
                .find(|(_, p)| self.near(**p, 24.))
                .map(|(i, _)| i)
            {
                self.collect(Cue::Herb, w.herbs[i]);
                self.gathered[i] = true;
                self.notice = if self.count() == w.herbs.len() {
                    "ALL HERBS FOUND / RETURN TO THE VILLAGE CHEST"
                } else {
                    "WILD HERB GATHERED"
                };
                self.notice_time = 3.;
            } else if self.near(w.chest, 27.) {
                if self.count() == w.herbs.len() {
                    self.complete = true;
                    self.guide = false;
                    self.notice = "DELIVERY COMPLETE / THANK YOU FOR HELPING";
                } else {
                    self.notice = "THE VILLAGE NEEDS ALL 6 HERBS";
                }
                self.notice_time = 4.;
            }
        }
    }
}
pub struct Village {
    menus: menus::Menus,
    soundtrack: Option<Soundtrack>,
    pub catalog: Catalog,
    pub world: World,
    pub state: State,
    pub camera: Camera2D,
    actions: InputMap<controls::Action>,
    ground: Canvas,
    navigation: Navigation,
    trail: Vec<(f32, f32)>,
    next_route: f32,
    frame: Canvas,
    viewport: Option<PixelViewport>,
    queue: RenderQueue,
    lighting: veyra::Lighting2D,
    stats: veyra::FrameStats,
    fps: f32,
    sample_load: Option<usize>,
}
impl Village {
    pub fn enable_audio(&mut self, settings: &veyra::Settings) -> Result<(), String> {
        self.soundtrack = Some(Soundtrack::new(veyra::Audio::new()?, settings)?);
        Ok(())
    }

    fn sync_viewport(&mut self, width: usize, height: usize) {
        let (w, h) = renderer::viewport(width, height);
        if (w, h) != (self.frame.width, self.frame.height) {
            self.frame.resize(w, h);
            self.camera.set_viewport_size(w, h);
            self.camera.snap_to(self.state.camera_target());
            self.stats = veyra::FrameStats::default();
            self.fps = 0.;
        }
        self.viewport = Some(PixelViewport::with_mode(
            w,
            h,
            width,
            height,
            veyra::ScaleMode::Stretch,
        ));
    }

    pub fn load(root: &Path) -> Result<Self, String> {
        let catalog = Catalog::load(root)?;
        let world = World::new(&catalog);
        let ground = world.ground(&catalog);
        let navigation = Navigation::new(&world);
        let mut state = State::new(world.herbs.len());
        state.title = Some(0);
        let camera = Camera2D::from_size(renderer::WIDTH, renderer::HEIGHT)
            .with_bounds(world.tiles.world_bounds())
            .with_center(state.camera_target());
        Ok(Self {
            catalog,
            world,
            state,
            camera,
            menus: menus::Menus::new(),
            soundtrack: None,
            actions: controls::bindings(),
            ground,
            navigation,
            trail: Vec::new(),
            next_route: 0.,
            frame: Canvas::new(renderer::WIDTH, renderer::HEIGHT),
            viewport: None,
            queue: RenderQueue::new(),
            lighting: veyra::Lighting2D::default(),
            stats: veyra::FrameStats::default(),
            fps: 0.,
            sample_load: None,
        })
    }
    #[cfg(test)]
    fn menu_click(&self, point: Vec2, ctl: &mut Controls) {
        if let Some(at) = self.viewport.and_then(|view| view.window_to_canvas(point)) {
            self.menus.click(&self.frame, &self.state, at, ctl);
        }
    }
    pub fn render(&mut self) {
        let (w, h) = (self.frame.width, self.frame.height);
        let mut camera = self.camera;
        if self.state.performance.is_some() {
            camera.snap_to(Vec2::new(480., 352.));
        }
        let offset = camera.pixel_offset();
        let cam = (offset.x as i32, offset.y as i32);
        for y in 0..h {
            let start = (cam.1 as usize + y) * self.ground.width + cam.0 as usize;
            self.frame.pixels[y * w..(y + 1) * w]
                .copy_from_slice(&self.ground.pixels[start..start + w]);
        }
        if let Some(test) = &self.state.performance {
            let limit = self.frame_limit(self.state.fps_cap);
            test.render(
                &mut self.frame,
                &self.catalog,
                &mut self.queue,
                &self.stats,
                limit,
            );
            return;
        }
        self.world
            .draw_water(&mut self.frame, &self.catalog, &camera);
        let commands = self.queue.begin();
        self.state.farm.field(
            &mut self.frame,
            &self.catalog,
            commands,
            offset,
            Vec2::new(self.state.x, self.state.y),
        );
        self.state
            .farm
            .landmarks(&mut self.frame, &self.catalog, offset);
        self.world.enqueue(commands, &camera);
        for (i, &(x, y)) in self.world.herbs.iter().enumerate() {
            if !self.state.gathered[i] {
                self.queue
                    .push(SpriteDraw::new(self.catalog.herb, Vec2::new(x, y)));
            }
        }
        for (i, (x, y)) in CRYSTALS.into_iter().enumerate() {
            if !self.state.mined[i] {
                self.queue
                    .push(SpriteDraw::new(self.catalog.crystal, Vec2::new(x, y)));
            }
        }
        let chest = self.world.chest;
        self.queue.push(SpriteDraw::new(
            self.state.chest_animation.sprite(&self.catalog.chest),
            Vec2::new(chest.0, chest.1),
        ));
        for (i, (x, y)) in [(584., 568.), (648., 612.), (616., 580.), (568., 616.)]
            .into_iter()
            .enumerate()
        {
            let t = self.state.time * 0.5 + i as f32 * 2.;
            let x = x + t.sin() * 8.;
            let y = y + t.cos() * 4.;
            let clip = if i < 2 {
                &self.catalog.pig
            } else {
                &self.catalog.sheep
            };
            self.queue.push(
                SpriteDraw::new(clip.sample(self.state.time + i as f32), Vec2::new(x, y))
                    .with_flip_x(i == 1),
            );
        }
        for (x, y) in [(832., 496.), (776., 184.)] {
            self.queue.push(SpriteDraw::new(
                self.catalog.slime.sample(self.state.time),
                Vec2::new(x, y),
            ));
        }
        let player = self.state.animation.sprite(self.player_clip());
        self.queue.push(
            SpriteDraw::new(player, Vec2::new(self.state.x, self.state.y))
                .with_flip_x(self.state.flip),
        );
        self.frame.render_sprites(
            &self.catalog.store,
            self.queue.sorted(),
            SpriteView::Offset(offset),
        );
        if self.state.title.is_none() {
            self.light_world(&camera);
            self.state.sparks.draw(&mut self.frame, Some(&camera));
            self.markers(cam);
            if !self.state.farm.open() {
                self.overlay();
            }
        }
        self.menus
            .draw(&mut self.frame, &self.state, &self.catalog, &self.actions);
    }
    fn markers(&mut self, cam: (i32, i32)) {
        let s = &self.state;
        let px = PIER.0 - cam.0 as f32;
        let py = PIER.1 - cam.1 as f32 + 23.;
        let wave = (s.time * 1.6).fract();
        for sign in [-1., 1.] {
            self.frame.fill_rect(
                px - 4. + sign * wave * 10.,
                py + wave * 4.,
                8.,
                1.,
                Color::hex(0xc3f9ff),
            );
        }
        if let Some(wait) = s.bite {
            let x = s.x - cam.0 as f32 + 6.;
            let y = s.y - cam.1 as f32 - 9.;
            let bob = py
                + if wait > 0. {
                    (s.time * 5.).sin()
                } else {
                    (s.time * 27.).sin() * 3.
                };
            for n in 0..=64 {
                let t = n as f32 / 64.;
                self.frame.fill_rect(
                    x + (px - x) * t,
                    y + (bob - y) * t,
                    1.,
                    1.,
                    Color::hex(0xfff0ca),
                );
            }
            if wait <= 0. {
                self.frame
                    .fill_rect(px + 6., bob - 15., 7., 14., Color::hex(0x304c46));
                self.frame
                    .fill_rect(px + 8., bob - 13., 3., 6., Color::hex(0xffd675));
                self.frame
                    .fill_rect(px + 8., bob - 6., 3., 3., Color::hex(0xffd675));
            }
            self.frame
                .fill_rect(px - 3., bob - 3., 6., 6., Color::hex(0x304c46));
            self.frame
                .fill_rect(px - 2., bob - 2., 4., 4., Color::hex(0xff6349));
            self.frame
                .fill_rect(px - 2., bob, 4., 2., Color::hex(0xfff0ca));
        } else {
            self.frame.draw_sprite(
                &self.catalog.store,
                self.catalog.fish[s.caught % 4],
                Vec2::new(px, (py - 5. + (s.time * 3.).sin() * 2.).trunc()),
                false,
            );
        }
        if s.guide {
            for (i, &(x, y)) in self.trail.iter().enumerate() {
                let x = x - cam.0 as f32;
                let y = y - cam.1 as f32;
                let bright = (s.time * 6. - i as f32 * 0.8).sin() > 0.4;
                self.frame
                    .fill_rect(x - 2., y - 2., 4., 4., Color::hex(0x627445));
                self.frame.fill_rect(
                    x - 1.,
                    y - 1.,
                    2.,
                    2.,
                    Color::hex(if bright { 0xffffff } else { 0xffdf64 }),
                );
            }
        }
        for (i, &(x, y)) in self
            .world
            .herbs
            .iter()
            .chain(std::iter::once(&self.world.chest))
            .enumerate()
        {
            let chest = i == s.gathered.len();
            if if chest {
                s.complete || s.count() != i
            } else {
                s.gathered[i]
            } {
                continue;
            }
            let sx = x - cam.0 as f32;
            let sy = y - cam.1 as f32 - 23. + (s.time * 3. + i as f32).sin().round();
            for dy in -4i32..=4 {
                let r = (4 - dy.abs()) as f32;
                self.frame.fill_rect(
                    sx - r,
                    sy + dy as f32,
                    r * 2. + 1.,
                    1.,
                    Color::hex(0x354932),
                );
                if r > 0. {
                    self.frame.fill_rect(
                        sx - r + 1.,
                        sy + dy as f32,
                        r * 2. - 1.,
                        1.,
                        Color::hex(if chest { 0xf6a7ef } else { 0xffed78 }),
                    );
                }
            }
            self.frame.fill_rect(sx, sy - 1., 1., 2., Color::WHITE);
        }
    }
    fn overlay(&mut self) {
        let c = &mut self.frame;
        let s = &self.state;
        let dark = ui::DARK;
        let cream = ui::CREAM;
        let assets = &self.catalog;
        let gems = s.mined.iter().filter(|&&v| v).count();
        let fish = assets.fish[s.caught.saturating_sub(1) % 4];
        ui::badge(c, 8., 8., 150., 25.);
        for (i, (icon, label)) in [
            (
                assets.herb,
                if s.complete {
                    "OK".to_string()
                } else {
                    format!("{}/6", s.count())
                },
            ),
            (assets.crystal, format!("{gems}/3")),
            (fish, format!("{}/4", s.caught.min(4))),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 8 + i as i32 * 50;
            if i > 0 {
                c.fill_rect(x as f32, 14., 1., 13., Color::hex(0x638278));
            }
            c.draw_sprite(
                &assets.store,
                icon,
                Vec2::new((x + 13) as f32, if i == 2 { 20. } else { 26. }),
                false,
            );
            self.menus
                .ui
                .label(c, veyra::Rect::new(x as f32 + 24., 8., 26., 25.), &label);
        }
        let right = c.width as f32;
        let bottom = c.height as f32;
        if s.show_fps && self.fps > 0. {
            ui::badge(c, right - 69., 8., 61., 19.);
            self.menus.ui.label(
                c,
                veyra::Rect::new(right - 60., 8., 52., 19.),
                &format!("FPS {:03}", self.fps.round() as u32),
            );
        }
        let time = &s.calendar;
        let label = format!(
            "D{}  {:02}.{:02}  {}X",
            time.day(),
            time.hour(),
            time.minute(),
            s.clock.speed()
        );
        let w = label.len() as f32 * 6. + 16.;
        ui::badge(c, right - w - 8., 37., w, 19.);
        self.menus.ui.label_colored(
            c,
            veyra::Rect::new(right - w, 37., w, 19.),
            &label,
            ui::GOLD,
        );
        let player = Vec2::new(s.x, s.y);
        s.farm.hud(c, assets, player, &self.menus.ui);
        let hint = s.hint(&self.world);
        let message = if s.paused || s.menu.is_some() || s.help {
            ""
        } else if s.notice_time > 0.
            && s.bite.is_none()
            && (hint.is_empty()
                || s.near(PIER, 22.)
                || s.farm.hint(player).is_some() && s.notice_time <= 1.)
        {
            s.notice
        } else {
            hint
        };
        if !message.is_empty() {
            let message = controls::hint(&self.actions, s.strings.text(message));
            let width = message.len() as f32 * 6. + 24.;
            let x = (right - width) / 2.;
            ui::badge(c, x, bottom - 33., width, 23.);
            self.menus.ui.label_colored(
                c,
                veyra::Rect::new(x + 12., bottom - 33., width - 20., 23.),
                &message,
                if s.bite.is_some_and(|t| t <= 0.) {
                    ui::GOLD
                } else {
                    cream
                },
            );
        }
        if s.minimap {
            c.fill_rect(right - 133., 65., 126., 102., dark);
            for (col, row, tile) in self.world.tiles.iter_cells() {
                let color = Color::hex(match tile {
                    Ground::Grass => 0x77AD65,
                    Ground::Path => 0xEACD7D,
                    Ground::Water => 0x52BCD0,
                    Ground::Bridge => 0xAD7C4F,
                    Ground::Soil => 0x90614E,
                });
                c.fill_rect(
                    right - 130. + col as f32 * 2.,
                    68. + row as f32 * 2.,
                    2.,
                    2.,
                    color,
                );
            }
            for (i, &(x, y)) in self.world.herbs.iter().enumerate() {
                if !s.gathered[i] {
                    c.fill_rect(
                        right - 131. + x / 8.,
                        67. + y / 8.,
                        3.,
                        3.,
                        Color::hex(0xFFF8BA),
                    );
                }
            }
            c.fill_rect(
                right - 131. + self.world.chest.0 / 8.,
                67. + self.world.chest.1 / 8.,
                3.,
                3.,
                Color::hex(0x8B4968),
            );
            for (i, (x, y)) in CRYSTALS.into_iter().enumerate() {
                if !s.mined[i] {
                    c.fill_rect(
                        right - 131. + x / 8.,
                        67. + y / 8.,
                        3.,
                        3.,
                        Color::hex(0x1644eb),
                    );
                }
            }
            c.fill_rect(
                right - 132. + PIER.0 / 8.,
                66. + PIER.1 / 8.,
                5.,
                5.,
                Color::hex(0xff913c),
            );
            c.fill_rect(
                right - 132. + SHOP.x / 8.,
                66. + SHOP.y / 8.,
                5.,
                5.,
                ui::GOLD,
            );
            c.fill_rect(
                right - 131. + s.x / 8.,
                67. + s.y / 8.,
                3.,
                3.,
                Color::WHITE,
            );
        }
    }
    /// Headless preview of the same render path used by the game window.
    pub fn snapshot(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        self.render();
        session::panels::preview(self);
        let mut output = Canvas::new(1440, 960);
        renderer::present(&self.frame, &mut output);
        let file = std::io::BufWriter::new(std::fs::File::create(path)?);
        let mut encoder = png::Encoder::new(file, 1440, 960);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        let mut rgb = Vec::with_capacity(output.pixels.len() * 3);
        for p in output.pixels {
            rgb.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
        writer.write_image_data(&rgb)?;
        Ok(())
    }
}
impl Game for Village {
    fn window_changed(&mut self, width: u32, height: u32, _: bool) {
        self.sync_viewport(width as usize, height as usize);
    }

    fn frame_limit(&self, _configured: Option<u32>) -> Option<u32> {
        if self.state.performance.is_some() {
            None
        } else {
            self.state.fps_cap
        }
    }

    fn update(&mut self, dt: f32, input: &Input) {
        let count = self.state.count();
        let was_menu =
            self.state.menu.is_some() || self.state.title.is_some() || self.state.farm.open();
        let mut ctl = controls::read(&self.actions, input);
        self.menus
            .update(&self.frame, &self.state, input, self.viewport, &mut ctl);
        let previous = self.state.time;
        self.state.tick(dt, ctl, &self.world);
        if let (Some(track), Some(cue)) = (&mut self.soundtrack, self.state.cue.take()) {
            track.play(cue);
        }
        self.world.update(self.state.time - previous);
        if self.state.title.is_some() || self.state.farm.open() {
            return;
        }
        if !self.state.help && !self.state.paused && self.state.menu.is_none() && !was_menu {
            let s = &self.state;
            if s.smooth_camera {
                self.camera.follow(s.camera_target(), 10., dt);
            } else {
                self.camera.snap_to(s.camera_target());
            }
            if !s.guide {
                self.trail.clear();
            } else if self.trail.is_empty() || count != s.count() || s.time >= self.next_route {
                let mut targets: Vec<_> = self
                    .world
                    .herbs
                    .iter()
                    .zip(&s.gathered)
                    .filter_map(|(&p, &done)| (!done).then_some(p))
                    .collect();
                if targets.is_empty() {
                    targets.push(self.world.chest);
                }
                self.trail = self.navigation.route(&self.world, (s.x, s.y), &targets);
                self.next_route = s.time + 0.12;
            }
        }
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        self.prepare(canvas);
        self.viewport = Some(renderer::present(&self.frame, canvas));
    }
}

impl Village {
    fn player_clip(&self) -> &veyra::Animation {
        let animations = if self.state.mining.is_some() {
            &self.catalog.mining
        } else {
            &self.catalog.player
        };
        &animations[self.state.clip]
    }

    fn prepare(&mut self, canvas: &Canvas) {
        self.sync_viewport(canvas.width, canvas.height);
        let load = self.state.performance.as_ref().map(|test| test.count);
        if self.sample_load != load {
            self.sample_load = load;
            self.stats = veyra::FrameStats::default();
            self.fps = 0.;
        }
        self.stats.record(Instant::now());
        self.fps = self.stats.fps().unwrap_or_default() as f32;
        self.render();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{WORLD_H, WORLD_W};
    fn village() -> Village {
        Village::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap()
    }

    #[test]
    fn farming_is_available_after_delivery_and_inventory_pauses_growth() {
        let mut game = village();
        let s = &mut game.state;
        s.title = None;
        s.complete = true;
        let world = &game.world;
        for i in 0..crate::farm::HEIGHT {
            for j in 0..crate::farm::WIDTH {
                let center = world
                    .tiles
                    .cell_center(crate::farm::COL + j, crate::farm::ROW + i);
                let goal = (center.x, center.y);
                assert_eq!(
                    game.navigation.route(world, (480., 384.), &[goal]).last(),
                    Some(&goal)
                );
            }
        }
        let goal = (SHOP.x, SHOP.y + 10.);
        assert_eq!(
            game.navigation.route(world, (480., 384.), &[goal]).last(),
            Some(&goal)
        );
        (s.x, s.y) = (280., 472.);
        let use_item = || Controls {
            interact: true,
            ..Default::default()
        };
        s.tick(0., use_item(), world);
        assert_eq!(s.hint(world), "E / WATER");
        s.tick(0., use_item(), world);
        s.tick(
            0.,
            Controls {
                inventory: true,
                ..Default::default()
            },
            world,
        );
        for _ in 0..130 {
            s.tick(0.1, Controls::default(), world);
        }
        assert_eq!(s.time, 0.);
        s.tick(
            0.,
            Controls {
                menu: true,
                ..Default::default()
            },
            world,
        );
        assert_eq!(s.hint(world), "GROWING");
        for _ in 0..130 {
            s.tick(0.1, Controls::default(), world);
        }
        assert_eq!(s.hint(world), "E / HARVEST");
        s.tick(0., use_item(), world);
        (s.x, s.y) = goal;
        s.tick(0., use_item(), world);
        assert!(s.farm.open());
        let mut canvas = Canvas::new(960, 640);
        game.draw(&mut canvas);
        let mut ctl = Controls::default();
        game.menu_click(Vec2::new(240., 156.) * 2., &mut ctl);
        assert!(ctl.confirm);
        assert_eq!(ctl.select, 3);
        game.state.tick(0., ctl, &game.world);
        game.state.tick(
            0.,
            Controls {
                menu: true,
                ..Default::default()
            },
            &game.world,
        );
        assert!(!game.state.farm.open());
    }

    #[test]
    fn settings_change_fps_and_performance_restores_the_selected_limit() {
        let mut game = village();
        let startup = Some(75);
        game.state.fps_cap = startup;
        let step = |g: &mut Village, ctl| g.state.tick(0., ctl, &g.world);
        step(
            &mut game,
            Controls {
                settings: true,
                ..Default::default()
            },
        );
        step(
            &mut game,
            Controls {
                select: -1,
                ..Default::default()
            },
        );
        assert_eq!(game.state.menu, Some(SETTINGS - 1));
        for (adjust, expected) in [
            (1, Some(90)),
            (-1, Some(60)),
            (-1, Some(30)),
            (-1, None),
            (1, Some(30)),
        ] {
            step(
                &mut game,
                Controls {
                    adjust,
                    toggle: true,
                    ..Default::default()
                },
            );
            assert_eq!(game.frame_limit(startup), expected);
        }
        let back = || Controls {
            menu: true,
            ..Default::default()
        };
        step(&mut game, back());
        step(
            &mut game,
            Controls {
                select: -1,
                confirm: true,
                ..Default::default()
            },
        );
        assert_eq!(game.frame_limit(startup), None);
        step(&mut game, back());
        assert_eq!(game.frame_limit(startup), Some(30));
        assert_eq!(game.state.time, 0.);
    }

    #[test]
    fn animations_freeze_with_gameplay_and_chest_stays_open() {
        let mut game = village();
        let s = &mut game.state;
        s.title = None;
        s.complete = true;
        s.tick(0.1, Controls::default(), &game.world);
        s.paused = true;
        let before = (s.animation, s.chest_animation);
        s.tick(0.1, Controls::default(), &game.world);
        assert_eq!(before, (s.animation, s.chest_animation));
        s.paused = false;
        for _ in 0..15 {
            s.tick(0.1, Controls::default(), &game.world);
        }
        let chest = &game.catalog.chest;
        assert!(s.chest_animation.is_finished(chest));
        assert_eq!(s.chest_animation.frame_index(chest), chest.len() - 1);
        assert!(!s.animation.is_finished(&game.catalog.player[s.clip]));
        for swing in &game.catalog.mining {
            assert!(swing.is_finished(game.world.mining_duration));
        }
    }

    #[test]
    fn camera_preserves_framing_and_clamps_to_map() {
        let mut game = village();
        let camera = &mut game.camera;
        assert_eq!(
            camera.world_to_screen(Vec2::new(game.state.x, game.state.y)),
            Vec2::new(240., 192.)
        );
        for (w, h) in [(480, 320), (640, 360), (960, 736)] {
            camera.set_viewport_size(w, h);
            camera.snap_to(Vec2::ZERO);
            assert_eq!(camera.pixel_offset(), Vec2::ZERO);
            camera.snap_to(Vec2::new(WORLD_W, WORLD_H));
            assert_eq!(
                camera.pixel_offset(),
                Vec2::new(WORLD_W - w as f32, WORLD_H - h as f32)
            );
        }
    }

    #[test]
    fn performance_load_and_sampling_are_isolated_from_gameplay() {
        let mut game = village();
        let mut canvas = Canvas::new(480, 320);
        game.state.show_fps = false;
        game.state.tick(
            0.,
            Controls {
                select: -1,
                ..Default::default()
            },
            &game.world,
        );
        game.state.tick(
            0.,
            Controls {
                confirm: true,
                ..Default::default()
            },
            &game.world,
        );
        game.draw(&mut canvas);
        assert_eq!(game.queue.len(), 500);
        game.stats = veyra::FrameStats::default();
        game.stats
            .record(Instant::now() - std::time::Duration::from_secs(1));
        game.draw(&mut canvas);
        assert!(game.fps > 0.);
        for (adjust, select, run, expected) in [
            (1, 0, false, 600),
            (0, -1, false, 601),
            (0, 1, false, 600),
            (-1, 0, true, 0),
            (1, 0, true, 1000),
        ] {
            game.state.tick(
                0.1,
                Controls {
                    adjust,
                    select,
                    run,
                    x: 1.,
                    ..Default::default()
                },
                &game.world,
            );
            game.draw(&mut canvas);
            assert_eq!(game.queue.len(), expected);
            assert_eq!(game.fps, 0.);
        }
        for _ in 0..21 {
            game.state.tick(
                0.1,
                Controls {
                    adjust: 1,
                    run: true,
                    ..Default::default()
                },
                &game.world,
            );
        }
        assert_eq!(game.state.performance.as_ref().unwrap().count, 20000);
        game.state.tick(
            0.1,
            Controls {
                menu: true,
                ..Default::default()
            },
            &game.world,
        );
        assert!(game.state.performance.is_none());
        assert_eq!(game.state.title, Some(3));
        assert_eq!(game.state.time, 0.);
        assert_eq!(game.state.x, 480.);
    }

    #[test]
    fn clicks_follow_the_scaled_menu_and_settings() {
        let mut game = village();
        for (w, h) in [(1440, 960), (1365, 767), (320, 216)] {
            game.draw(&mut Canvas::new(w, h));
            let scaled = |p: Vec2| {
                Vec2::new(
                    p.x * w as f32 / game.frame.width as f32,
                    p.y * h as f32 / game.frame.height as f32,
                )
            };
            let mut ctl = Controls::default();
            game.menu_click(scaled(ui::titles(&game.frame)[1].bounds.center()), &mut ctl);
            game.state.tick(0., ctl, &game.world);
            assert_eq!(game.state.menu, Some(0));
            let before = game.state.auto_run;
            let mut ctl = Controls::default();
            game.menu_click(
                scaled(ui::settings(&game.frame, &game.menus.ui)[2].bounds.center()),
                &mut ctl,
            );
            game.state.tick(0., ctl, &game.world);
            assert_ne!(before, game.state.auto_run);
            game.state.tick(
                0.,
                Controls {
                    menu: true,
                    ..Default::default()
                },
                &game.world,
            );
        }
    }

    #[test]
    fn resized_window_fills_every_pixel_even_at_the_map_edges() {
        let mut game = village();
        for (w, h) in [
            (1920, 1080),
            (1365, 767),
            (3440, 1440),
            (800, 1000),
            (640, 360),
        ] {
            let mut canvas = Canvas::new(w, h);
            canvas.pixels.fill(0xffffffff);
            game.state.x = WORLD_W - 60.;
            game.state.y = WORLD_H - 60.;
            game.camera.snap_to(game.state.camera_target());
            game.draw(&mut canvas);
            assert!(
                canvas
                    .pixels
                    .iter()
                    .all(|&p| p != 0xffffffff && p != 0x233E38)
            );
            let (vw, vh) = (game.frame.width, game.frame.height);
            assert!((vw as f32 - vh as f32 * w as f32 / h as f32).abs() < 2.);
            game.state.title = None;
            game.state.minimap = true;
        }
    }

    #[test]
    fn collecting_an_herb_plays_one_cue() {
        let game = village();
        let mut s = State::new(game.world.herbs.len());
        (s.x, s.y) = game.world.herbs[0];
        let interact = || Controls {
            interact: true,
            ..Default::default()
        };
        s.tick(0., interact(), &game.world);
        assert_eq!(s.cue, Some(Cue::Herb));
        assert_eq!(s.sparks.particles().len(), 14);
        s.paused = true;
        s.tick(0.1, Controls::default(), &game.world);
        assert_eq!(s.sparks.particles()[0].age, 0.);
        s.paused = false;
        for _ in 0..7 {
            s.tick(0.1, Controls::default(), &game.world);
        }
        assert!(s.sparks.particles().is_empty());
        s.tick(0., Controls::default(), &game.world);
        assert_eq!(s.cue, None);
    }

    #[test]
    fn fishing_at_the_pier_requires_a_timed_reel() {
        let game = village();
        let mut s = State::new(game.world.herbs.len());
        let w = &game.world;
        assert_eq!(
            game.navigation.route(w, (s.x, s.y), &[PIER]).last(),
            Some(&PIER)
        );
        (s.x, s.y) = PIER;
        let interact = || Controls {
            interact: true,
            ..Default::default()
        };
        s.tick(0., interact(), w);
        s.tick(0.1, interact(), w);
        assert_eq!(s.caught, 0);
        s.tick(0., interact(), w);
        let wait = s.bite;
        s.tick(
            0.1,
            Controls {
                pause: true,
                ..Default::default()
            },
            w,
        );
        s.tick(0.1, Controls::default(), w);
        assert_eq!(wait, s.bite);
        s.tick(
            0.1,
            Controls {
                pause: true,
                ..Default::default()
            },
            w,
        );
        for _ in 0..40 {
            s.tick(0.1, Controls::default(), w);
        }
        assert!(s.bite.is_none());
        assert_eq!(s.caught, 0);
        for n in 1..=4 {
            s.tick(0., interact(), w);
            for _ in 0..26 {
                if s.bite.unwrap() <= 0. {
                    break;
                }
                s.tick(0.1, Controls::default(), w);
            }
            s.tick(0., interact(), w);
            assert_eq!(s.caught, n);
            assert_eq!(s.cue, Some(Cue::Fish));
        }
    }

    #[test]
    fn title_routes_input_without_advancing_the_game() {
        let mut game = village();
        let s = &mut game.state;
        let mut step = |c| s.tick(0.1, c, &game.world);
        step(Controls {
            select: 1,
            y: 1.,
            ..Default::default()
        });
        step(Controls {
            confirm: true,
            toggle: true,
            ..Default::default()
        });
        step(Controls {
            toggle: true,
            ..Default::default()
        });
        step(Controls {
            menu: true,
            ..Default::default()
        });
        step(Controls {
            select: -1,
            ..Default::default()
        });
        step(Controls {
            confirm: true,
            interact: true,
            ..Default::default()
        });
        assert!(!s.show_fps);
        assert_eq!(s.title, None);
        assert_eq!(s.time, 0.);
        assert_eq!(s.y, 384.);
        s.tick(
            0.1,
            Controls {
                menu: true,
                ..Default::default()
            },
            &game.world,
        );
        assert_eq!(s.title, Some(0));
        s.tick(
            0.1,
            Controls {
                menu: true,
                ..Default::default()
            },
            &game.world,
        );
        assert_eq!(s.title, None);
    }

    #[test]
    fn title_click_uses_resized_frame_before_draw() {
        let mut game = village();
        game.state.title = Some(0);
        for (width, height) in [(960, 640), (1371, 711)] {
            game.window_changed(width, height, true);
            let (w, h) = renderer::viewport(width as usize, height as usize);
            assert_eq!((game.frame.width, game.frame.height), (w, h));
            let point = ui::titles(&game.frame)[2].bounds.center();
            let mut ctl = Controls::default();
            game.menu_click(
                Vec2::new(
                    point.x * width as f32 / w as f32,
                    point.y * height as f32 / h as f32,
                ),
                &mut ctl,
            );
            assert!(ctl.confirm);
            assert_eq!(ctl.select, 2);
        }
    }

    #[test]
    fn crystals_are_reachable_and_mined_once_after_the_swing() {
        let mut game = village();
        game.state.tick(
            0.,
            Controls {
                confirm: true,
                ..Default::default()
            },
            &game.world,
        );
        for (i, pos) in CRYSTALS.into_iter().enumerate() {
            let path = game.navigation.route(&game.world, (480., 384.), &[pos]);
            assert_eq!(path.last(), Some(&pos));
            let s = &mut game.state;
            (s.x, s.y) = (pos.0 - 16., pos.1);
            assert!(game.world.can_stand(s.x, s.y));
            s.tick(
                0.1,
                Controls {
                    mine: true,
                    ..Default::default()
                },
                &game.world,
            );
            assert_eq!(s.mining, Some(i));
            assert!(!s.mined[i]);
            for _ in 0..7 {
                s.tick(
                    0.1,
                    Controls {
                        x: 1.,
                        ..Default::default()
                    },
                    &game.world,
                );
            }
            assert_eq!(s.x, pos.0 - 16.);
            assert!(s.mined[i]);
            assert_eq!(s.cue, Some(Cue::Crystal));
            assert_eq!(s.nearby_crystal(), None);
        }
    }
}
