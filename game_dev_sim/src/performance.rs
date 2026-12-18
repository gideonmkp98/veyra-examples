use std::time::Instant;

pub enum Launch {
    Run(Option<u32>),
    Help,
}

pub fn parse_args(args: &[String]) -> Result<Launch, &'static str> {
    match args {
        [] => Ok(Launch::Run(Some(144))),
        [help] if help == "--help" || help == "-h" => Ok(Launch::Help),
        [flag, value] if flag == "--fps" => {
            if value == "unlimited" {
                return Ok(Launch::Run(None));
            }
            match value.parse::<u32>() {
                Ok(fps @ 1..=1000) => Ok(Launch::Run(Some(fps))),
                _ => Err("Gebruik --fps met 1 t/m 1000 of unlimited."),
            }
        }
        _ => Err("Gebruik: cargo run -p game_dev_sim -- [--fps 144|unlimited]"),
    }
}

/// Draw callback frequency, measured with real elapsed time rather than the
/// engine's clamped simulation dt. This is not a GPU/display-present metric.
pub struct FrameStats {
    sample_start: Option<Instant>,
    intervals: u32,
    fps: Option<f64>,
    limit: Option<u32>,
}

impl FrameStats {
    pub fn new(limit: Option<u32>) -> Self {
        Self {
            sample_start: None,
            intervals: 0,
            fps: None,
            limit,
        }
    }

    pub fn set_limit(&mut self, limit: Option<u32>) {
        if self.limit != limit {
            *self = Self::new(limit);
        }
    }

    pub fn record(&mut self, now: Instant) {
        let Some(start) = self.sample_start else {
            self.sample_start = Some(now);
            return;
        };
        self.intervals += 1;
        let elapsed = now.duration_since(start).as_secs_f64();
        if elapsed >= 0.5 {
            self.fps = Some(f64::from(self.intervals) / elapsed);
            self.intervals = 0;
            self.sample_start = Some(now);
        }
    }

    pub fn label(&self) -> String {
        let fps = self
            .fps
            .map_or_else(|| "...".into(), |fps| format!("{fps:.1}"));
        let limit = self
            .limit
            .map_or_else(|| "OFF".into(), |fps| fps.to_string());
        let ms = self
            .fps
            .map_or_else(|| "...".into(), |f| format!("{:.1}", 1000. / f));
        format!("FPS {fps} / {ms} MS / MAX {limit}")
    }
}
