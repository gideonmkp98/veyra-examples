use crate::controls;
use crate::{
    camera::Camera,
    catalog::Catalog,
    graphics::renderer::{self, Draw},
    navigation::Navigation,
    performance::Performance,
    ui,
    world::{COLS, Ground, PIER, ROWS, World},
};
use std::{path::Path, time::Instant};
use veyra::{Canvas, Color, Game, Input, InputMap, Vec2};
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
}
pub struct State {
    pub x: f32,
    pub y: f32,
    pub time: f32,
    pub animation: f32,
    pub clip: usize,
    pub flip: bool,
    pub title: Option<usize>,
    started: bool,
    performance: Option<Performance>,
    caught: usize,
    // Seconds until a bite, then a short negative interval to reel in.
    bite: Option<f32>,
    mined: [bool; CRYSTALS.len()],
    mining: Option<usize>,
    pub gathered: Vec<bool>,
    pub complete: bool,
    pub opened: f32,
    pub minimap: bool,
    pub help: bool,
    pub paused: bool,
    pub menu: Option<usize>,
    pub show_fps: bool,
    pub smooth_camera: bool,
    pub auto_run: bool,
    pub guide: bool,
    pub notice: &'static str,
    pub notice_time: f32,
}
impl State {
    pub fn new(count: usize) -> Self {
        Self {
            x: 480.,
            y: 384.,
            time: 0.,
            animation: 0.,
            clip: 0,
            flip: false,
            title: None,
            started: false,
            performance: None,
            caught: 0,
            bite: None,
            mined: [false; CRYSTALS.len()],
            mining: None,
            gathered: vec![false; count],
            complete: false,
            opened: 0.,
            minimap: false,
            help: false,
            paused: false,
            menu: None,
            show_fps: true,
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
    pub fn near(&self, pos: (f32, f32), distance: f32) -> bool {
        Vec2::new(self.x, self.y).distance_to(Vec2::new(pos.0, pos.1)) < distance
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
            let row = (row as i32 + c.select).rem_euclid(4) as usize;
            self.menu = Some(row);
            if c.toggle {
                let option = match row {
                    0 => &mut self.show_fps,
                    1 => &mut self.smooth_camera,
                    2 => &mut self.auto_run,
                    _ => &mut self.minimap,
                };
                *option = !*option;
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
        self.notice_time = (self.notice_time - dt).max(0.);
        if self.complete {
            self.opened = (self.opened + dt * 6.).min(4.);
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
                    self.caught += 1;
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
            self.animation = 0.;
            self.bite = Some(1.2 + (self.time * 2.).sin().abs() * 1.3);
            self.notice_time = 0.;
            return;
        }
        if let Some(i) = self.mining {
            self.animation += dt;
            if self.animation >= 0.7 {
                self.mined[i] = true;
                self.mining = None;
                self.animation = 0.;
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
                self.animation = 0.;
                self.notice_time = 0.;
                return;
            }
            self.notice = "LOOK FOR BLUE CRYSTALS ON THE MAP / M";
            self.notice_time = 1.5;
        }
        let direction = Vec2::new(c.x, c.y);
        let run = c.run || self.auto_run;
        let speed = if run { 112. } else { 66. };
        let Vec2 { x: dx, y: dy } = direction / direction.length().max(1.) * speed * dt;
        let before = Vec2::new(self.x, self.y);
        let steps = (dx.abs().max(dy.abs()) / 2.).ceil().max(1.) as usize;
        for _ in 0..steps {
            let nx = self.x + dx / steps as f32;
            if w.can_stand(nx, self.y) {
                self.x = nx;
            }
            let ny = self.y + dy / steps as f32;
            if w.can_stand(self.x, ny) {
                self.y = ny;
            }
        }
        let moving = before.distance_to(Vec2::new(self.x, self.y)) > 0.01;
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
            self.animation = 0.;
            self.clip = clip;
        }
        self.animation += dt;
        if c.interact && !self.complete {
            if let Some(i) = w
                .herbs
                .iter()
                .enumerate()
                .filter(|(i, _)| !self.gathered[*i])
                .find(|(_, p)| self.near(**p, 24.))
                .map(|(i, _)| i)
            {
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
    pub catalog: Catalog,
    pub world: World,
    pub state: State,
    pub camera: Camera,
    actions: InputMap<controls::Action>,
    ground: Canvas,
    navigation: Navigation,
    trail: Vec<(f32, f32)>,
    next_route: f32,
    frame: Canvas,
    queue: Vec<Draw>,
    frames: u32,
    last_sample: Instant,
    fps: f32,
    pub fps_cap: Option<u32>,
    sample_load: Option<usize>,
}
impl Village {
    pub fn load(root: &Path) -> Result<Self, String> {
        let catalog = Catalog::load(root)?;
        let world = World::new(&catalog);
        let ground = world.ground(&catalog);
        let navigation = Navigation::new(&world);
        let mut state = State::new(world.herbs.len());
        state.title = Some(0);
        let camera = Camera::centered(state.x, state.y);
        Ok(Self {
            catalog,
            world,
            state,
            camera,
            actions: controls::bindings(),
            ground,
            navigation,
            trail: Vec::new(),
            next_route: 0.,
            frame: Canvas::new(480, 320),
            queue: Vec::new(),
            frames: 0,
            last_sample: Instant::now(),
            fps: 0.,
            fps_cap: Some(60),
            sample_load: None,
        })
    }
    pub fn render(&mut self) {
        let (w, h) = (self.frame.width, self.frame.height);
        let cam = if self.state.performance.is_some() {
            Camera::centered(480., 384.).offset((w, h))
        } else {
            self.camera.offset((w, h))
        };
        for y in 0..h {
            let start = (cam.1 as usize + y) * self.ground.width + cam.0 as usize;
            self.frame.pixels[y * w..(y + 1) * w]
                .copy_from_slice(&self.ground.pixels[start..start + w]);
        }
        if let Some(test) = &self.state.performance {
            test.render(
                &mut self.frame,
                &self.catalog,
                &mut self.queue,
                self.fps,
                self.fps_cap,
            );
            return;
        }
        self.queue.clear();
        self.world.enqueue(&mut self.queue, cam, (w, h));
        for (i, &(x, y)) in self.world.herbs.iter().enumerate() {
            if !self.state.gathered[i] {
                self.queue.push(Draw {
                    sprite: self.catalog.herb,
                    x,
                    y,
                    depth: y,
                    flip: false,
                });
            }
        }
        for (i, (x, y)) in CRYSTALS.into_iter().enumerate() {
            if !self.state.mined[i] {
                self.queue.push(Draw {
                    sprite: self.catalog.crystal,
                    x,
                    y,
                    depth: y,
                    flip: false,
                });
            }
        }
        let chest = self.world.chest;
        self.queue.push(Draw {
            sprite: self.catalog.chest[self.state.opened as usize],
            x: chest.0,
            y: chest.1,
            depth: chest.1,
            flip: false,
        });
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
            self.queue.push(Draw {
                sprite: clip.sample(self.state.time + i as f32),
                x,
                y,
                depth: y,
                flip: i == 1,
            });
        }
        for (x, y) in [(832., 496.), (776., 184.)] {
            self.queue.push(Draw {
                sprite: self.catalog.slime.sample(self.state.time),
                x,
                y,
                depth: y,
                flip: false,
            });
        }
        self.queue.push(Draw {
            sprite: if self.state.mining.is_some() {
                &self.catalog.mining
            } else {
                &self.catalog.player
            }[self.state.clip]
                .sample(self.state.animation),
            x: self.state.x,
            y: self.state.y,
            depth: self.state.y,
            flip: self.state.flip,
        });
        renderer::draw_sorted(&mut self.frame, &self.catalog.store, &mut self.queue, cam);
        if let Some(row) = self.state.title {
            if !self.state.help && self.state.menu.is_none() {
                ui::title(&mut self.frame, &self.catalog, row, self.state.started);
            }
        } else {
            self.markers(cam);
            self.overlay();
        }
        self.panels();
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
            renderer::blit(
                &mut self.frame,
                &self.catalog.store,
                self.catalog.fish[s.caught % 4],
                (px as i32, (py - 5. + (s.time * 3.).sin() * 2.) as i32),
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
            renderer::blit(
                c,
                &assets.store,
                icon,
                (x + 13, if i == 2 { 20 } else { 26 }),
                false,
            );
            ui::text(c, &label, x as f32 + 24., 17., 1., cream);
        }
        let right = c.width as f32;
        let bottom = c.height as f32;
        if s.show_fps && self.fps > 0. {
            ui::badge(c, right - 69., 8., 61., 19.);
            ui::text(
                c,
                &format!("FPS {:03}", self.fps.round() as u32),
                right - 60.,
                14.,
                1.,
                cream,
            );
        }
        let hint = s.hint(&self.world);
        let message =
            if s.notice_time > 0. && s.bite.is_none() && (hint.is_empty() || s.near(PIER, 22.)) {
                s.notice
            } else {
                hint
            };
        if !message.is_empty() {
            let width = message.len() as f32 * 6. + 24.;
            let x = (right - width) / 2.;
            ui::badge(c, x, bottom - 33., width, 23.);
            ui::text(
                c,
                message,
                x + 12.,
                bottom - 25.,
                1.,
                if s.bite.is_some_and(|t| t <= 0.) {
                    ui::GOLD
                } else {
                    cream
                },
            );
        }
        if s.minimap {
            c.fill_rect(right - 133., 65., 126., 102., dark);
            for row in 0..ROWS {
                for col in 0..COLS {
                    let color = Color::hex(match self.world.tiles[row * COLS + col] {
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
                right - 131. + s.x / 8.,
                67. + s.y / 8.,
                3.,
                3.,
                Color::WHITE,
            );
        }
    }
    fn panels(&mut self) {
        let c = &mut self.frame;
        let s = &self.state;
        let (dx, dy) = ui::panel_offset(c);
        let dark = ui::DARK;
        let cream = ui::CREAM;
        if s.help || s.paused {
            c.fill_rect(dx + 69., dy + 79., 342., 170., dark);
            c.fill_rect(dx + 72., dy + 82., 336., 164., cream);
            ui::text(
                c,
                if s.paused {
                    "PAUSED"
                } else {
                    "WELCOME TO CLOVER"
                },
                dx + 92.,
                dy + 96.,
                2.,
                dark,
            );
            let lines = if s.paused {
                vec!["P / RETURN TO THE VILLAGE"]
            } else {
                vec![
                    "GATHER 6 SPARKLING HERBS AROUND THE MAP.",
                    "RETURN THEM TO THE CHEST IN THE SQUARE.",
                    "WASD OR ARROWS / WALK",
                    "SHIFT / RUN    E / GATHER OR DELIVER",
                    "M MAP / Q TRAIL / O SETTINGS / P PAUSE",
                    "F OR LEFT CLICK / MINE 3 BLUE CRYSTALS",
                    "E AT THE PIER / CAST THEN REEL ON A BITE",
                    "H OR TAB / BACK    F11 / FULLSCREEN",
                ]
            };
            for (i, line) in lines.iter().enumerate() {
                ui::text(c, line, dx + 91., dy + 122. + i as f32 * 15., 1., dark);
            }
        }
        if let Some(row) = s.menu {
            c.fill_rect(dx + 64., dy + 67., 352., 196., dark);
            c.fill_rect(dx + 68., dy + 71., 344., 188., cream);
            ui::text(c, "SETTINGS", dx + 88., dy + 85., 2., dark);
            for (i, (label, on)) in [
                ("FPS COUNTER", s.show_fps),
                ("SMOOTH CAMERA", s.smooth_camera),
                ("ALWAYS RUN", s.auto_run),
                ("MINIMAP", s.minimap),
            ]
            .into_iter()
            .enumerate()
            {
                let y = dy + 116. + i as f32 * 25.;
                if i == row {
                    c.fill_rect(dx + 83., y - 6., 314., 19., dark);
                }
                let ink = if i == row { cream } else { dark };
                ui::text(c, label, dx + 92., y, 1., ink);
                ui::text(c, if on { "ON" } else { "OFF" }, dx + 364., y, 1., ink);
            }
            ui::text(
                c,
                "UP / DOWN SELECT    ENTER CHANGE",
                dx + 90.,
                dy + 224.,
                1.,
                dark,
            );
            ui::text(c, "O OR TAB / RETURN", dx + 90., dy + 240., 1., dark);
        }
    }
    /// Headless preview of the same render path used by the game window.
    pub fn snapshot(&mut self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
        self.render();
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
    fn update(&mut self, dt: f32, input: &Input) {
        let count = self.state.count();
        let was_menu = self.state.menu.is_some() || self.state.title.is_some();
        self.state
            .tick(dt, controls::read(&self.actions, input), &self.world);
        if self.state.title.is_some() {
            return;
        }
        if !self.state.help && !self.state.paused && self.state.menu.is_none() && !was_menu {
            let s = &self.state;
            if s.smooth_camera {
                self.camera.follow(s.x, s.y, dt.clamp(0., 0.1));
            } else {
                self.camera = Camera::centered(s.x, s.y);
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
        let (w, h) = renderer::viewport(canvas.width, canvas.height);
        let load = self.state.performance.as_ref().map(|test| test.count);
        let resized = (w, h) != (self.frame.width, self.frame.height);
        if resized {
            self.frame.resize(w, h);
        }
        if resized || self.sample_load != load {
            self.sample_load = load;
            self.last_sample = Instant::now();
            self.frames = 0;
            self.fps = 0.;
        } else {
            self.frames += 1;
            let elapsed = self.last_sample.elapsed().as_secs_f32();
            if elapsed >= 0.5 {
                self.fps = self.frames as f32 / elapsed;
                self.frames = 0;
                self.last_sample = Instant::now();
            }
        }
        self.render();
        renderer::present(&self.frame, canvas);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn village() -> Village {
        Village::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap()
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
        game.last_sample = Instant::now() - std::time::Duration::from_secs(1);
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
            game.camera = Camera::centered(9999., 9999.);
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
            assert_eq!(s.nearby_crystal(), None);
        }
    }
}
