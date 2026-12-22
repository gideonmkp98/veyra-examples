use super::*;
use crate::farm::FarmSave;
use serde::{Deserialize, Serialize};
use veyra::{SaveFile, Settings};

#[derive(Serialize, Deserialize)]
pub(super) struct Preferences {
    pub options: Settings,
    pub fps: bool,
    pub smooth: bool,
    pub run: bool,
    pub map: bool,
    #[serde(default)]
    pub dutch: bool,
    #[serde(default)]
    pub large_ui: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            options: Settings {
                width: 1440,
                height: 960,
                ..Settings::default()
            },
            fps: true,
            smooth: true,
            run: false,
            map: false,
            dutch: false,
            large_ui: false,
        }
    }
}

impl Preferences {
    pub fn apply(&self, v: &mut Village) {
        v.state
            .strings
            .set_locale(if self.dutch { "nl" } else { "en" });
        v.state.large_ui = self.large_ui;
        v.state.show_fps = self.fps;
        v.state.smooth_camera = self.smooth;
        v.state.auto_run = self.run;
        v.state.minimap = self.map;
        v.state.fps_cap = self.options.target_fps;
        v.actions = controls::configured(&self.options);
        if let Some(track) = &mut v.soundtrack {
            track.apply(&self.options);
        }
    }

    pub fn capture(&mut self, s: &State) {
        self.dutch = s.strings.locale() == "nl";
        self.large_ui = s.large_ui;
        self.fps = s.show_fps;
        self.smooth = s.smooth_camera;
        self.run = s.auto_run;
        self.map = s.minimap;
        self.options.target_fps = s.fps_cap;
    }

    pub fn load(root: &Path) -> Result<Self, String> {
        let prefs: Self = SaveFile::new(root.join("settings.json"), 1)
            .load_or_default()
            .map_err(|e| e.to_string())?;
        prefs.options.validate().map_err(|e| e.to_string())?;
        if prefs.options.width > 16384 || prefs.options.height > 16384 {
            return Err("Invalid window size".into());
        }
        Ok(prefs)
    }

    pub fn save(&self, root: &Path) -> Result<(), String> {
        self.options.validate().map_err(|e| e.to_string())?;
        SaveFile::new(root.join("settings.json"), 1)
            .save(self)
            .map_err(|e| e.to_string())
    }
}

#[derive(Serialize, Deserialize)]
struct Progress {
    #[serde(default)]
    names: Names,
    x: f32,
    y: f32,
    time: f32,
    day: u64,
    hour: u32,
    minute: u32,
    speed: f32,
    gathered: Vec<bool>,
    complete: bool,
    guide: bool,
    mined: [bool; CRYSTALS.len()],
    caught: usize,
    farm: FarmSave,
}

fn file(root: &Path, slot: usize) -> SaveFile {
    SaveFile::new(root.join(format!("slot-{slot}.json")), 1)
}

pub(super) fn save(root: &Path, slot: usize, s: &State) -> Result<(), String> {
    let data = Progress {
        names: s.names.clone(),
        x: s.x,
        y: s.y,
        time: s.time,
        day: s.calendar.day(),
        hour: s.calendar.hour(),
        minute: s.calendar.minute(),
        speed: s.clock.speed(),
        gathered: s.gathered.clone(),
        complete: s.complete,
        guide: s.guide,
        mined: s.mined,
        caught: s.caught,
        farm: s.farm.snapshot(),
    };
    file(root, slot).save(&data).map_err(|e| e.to_string())
}

pub(super) fn load(root: &Path, slot: usize, v: &mut Village) -> Result<(), String> {
    let data: Progress = file(root, slot).load().map_err(|e| e.to_string())?;
    if !v.world.can_stand(data.x, data.y)
        || data.gathered.len() != v.world.herbs.len()
        || data.complete && !data.gathered.iter().all(|&b| b)
        || data.caught > 1_000_000_000
        || !SPEEDS.contains(&data.speed)
        || data.time < 0.
        || !data.time.is_finite()
    {
        return Err("Invalid game state".into());
    }
    let mut next = State::new(data.gathered.len());
    next.calendar.set_time(data.day, data.hour, data.minute)?;
    next.clock.set_speed(data.speed);
    next.farm = data.farm.restore()?;
    next.names = data.names;
    next.x = data.x;
    next.y = data.y;
    next.time = data.time;
    next.gathered = data.gathered;
    next.complete = data.complete;
    if next.complete {
        next.chest_animation.update(10.);
    }
    next.guide = data.guide;
    next.caught = data.caught;
    next.mined = data.mined;
    next.started = true;
    next.notice = "GAME LOADED";
    next.notice_time = 2.;
    next.fps_cap = v.state.fps_cap;
    next.smooth_camera = v.state.smooth_camera;
    next.auto_run = v.state.auto_run;
    next.minimap = v.state.minimap;
    next.show_fps = v.state.show_fps;
    next.strings.set_locale(v.state.strings.locale());
    next.large_ui = v.state.large_ui;
    v.camera.snap_to(next.camera_target());
    v.state = next;
    v.trail.clear();
    v.next_route = 0.;
    Ok(())
}

pub(super) fn describe(root: &Path, slot: usize) -> Option<String> {
    match file(root, slot).load::<Progress>() {
        Ok(data) => Some(format!(
            "DAY {}   {:02}:{:02}",
            data.day, data.hour, data.minute
        )),
        Err(veyra::SaveError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(_) => Some("UNREADABLE".into()),
    }
}
