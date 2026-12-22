use std::{fs, path::PathBuf};
use veyra::{Canvas, Color, PixelViewport};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub fit: bool,
    pub fps: u32,
    pub effects: bool,
    pub hints: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            fit: true,
            fps: 60,
            effects: true,
            hints: true,
        }
    }
}
impl Settings {
    fn path() -> Option<PathBuf> {
        let root = if cfg!(windows) {
            std::env::var_os("APPDATA").map(PathBuf::from)
        } else if cfg!(target_os = "macos") {
            std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
        } else {
            std::env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        };
        Some(root?.join("Getij").join("settings.txt"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    fn parse(s: &str) -> Self {
        let mut value = Self::default();
        for line in s.lines() {
            if let Some((key, v)) = line.split_once('=') {
                match key {
                    "fit" => value.fit = v.parse().unwrap_or(true),
                    "fps" => {
                        value.fps = match v {
                            "30" => 30,
                            "120" => 120,
                            _ => 60,
                        }
                    }
                    "effects" => value.effects = v.parse().unwrap_or(true),
                    "hints" => value.hints = v.parse().unwrap_or(true),
                    _ => {}
                }
            }
        }
        value
    }
    fn encode(self) -> String {
        format!(
            "fit={}\nfps={}\neffects={}\nhints={}\n",
            self.fit, self.fps, self.effects, self.hints
        )
    }
    pub fn save(self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| std::io::Error::other("Geen instellingenmap"))?;
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, self.encode())
    }
    pub fn change(&mut self, row: usize) {
        match row {
            0 => self.fit = !self.fit,
            1 => {
                self.fps = match self.fps {
                    30 => 60,
                    60 => 120,
                    _ => 30,
                }
            }
            2 => self.effects = !self.effects,
            3 => self.hints = !self.hints,
            _ => {}
        }
    }
}

pub fn scale_mode(fit: bool) -> veyra::ScaleMode {
    if fit {
        veyra::ScaleMode::Fit
    } else {
        veyra::ScaleMode::IntegerFit
    }
}

pub fn present(world: &Canvas, c: &mut Canvas, fit: bool) -> PixelViewport {
    let border = Color::hex(0x102c38);
    world.present_to_with_mode(c, border, scale_mode(fit))
}

#[cfg(test)]
mod tests {
    use super::*;
    use veyra::Vec2;
    #[test]
    fn settings_round_trip() {
        let mut s = Settings::default();
        for i in 0..4 {
            s.change(i);
        }
        assert_eq!(Settings::parse(&s.encode()), s);
        assert_eq!(Settings::parse("fps=0\nfit=no"), Settings::default());
    }
    #[test]
    fn widescreen_matches_mouse() {
        let mut c = Canvas::new(1920, 1080);
        let mut w = Canvas::new(432, 240);
        w.set_pixel(216, 120, Color::WHITE);
        let v = present(&w, &mut c, true);
        assert_eq!((v.left, v.width, v.height), (0, 1920, 1067));
        assert_eq!(c.pixels[540 * 1920 + 960], 0xffffff);
        let p = v.window_to_canvas(Vec2::new(960., 540.)).unwrap();
        assert_eq!((p.x as i32, p.y as i32), (216, 120));
        assert!(v.window_to_canvas(Vec2::new(0., 0.)).is_none());
        assert_eq!(present(&w, &mut c, false).width, 1728);
    }
}
