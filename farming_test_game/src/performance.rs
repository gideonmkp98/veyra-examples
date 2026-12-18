use std::time::Instant;

pub enum Launch {
    Run(Option<u32>),
    Help,
}

pub fn parse_args(args: &[String]) -> Result<Launch, &'static str> {
    match args {
        [] => Ok(Launch::Run(Some(60))),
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
        _ => Err("Gebruik: cargo run -p farming_test_game -- [--fps 60|unlimited]"),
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
        format!("FPS {fps} / MAX {limit}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn measures_real_time_including_slow_frames() {
        let start = Instant::now();
        let mut stats = FrameStats::new(Some(60));
        stats.record(start);
        for i in 1..=30 {
            stats.record(start + Duration::from_secs_f64(f64::from(i) / 60.));
        }
        assert_eq!(stats.label(), "FPS 60.0 / MAX 60");
        stats.record(start + Duration::from_secs_f64(2.5));
        assert_eq!(stats.label(), "FPS 0.5 / MAX 60");
    }

    #[test]
    fn startup_limits_and_invalid_arguments() {
        let parse =
            |args: &[&str]| parse_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(matches!(parse(&[]), Ok(Launch::Run(Some(60)))));
        assert!(matches!(
            parse(&["--fps", "144"]),
            Ok(Launch::Run(Some(144)))
        ));
        assert!(matches!(
            parse(&["--fps", "unlimited"]),
            Ok(Launch::Run(None))
        ));
        assert!(matches!(parse(&["--help"]), Ok(Launch::Help)));
        for value in ["0", "-1", "1001", "NaN"] {
            assert!(parse(&["--fps", value]).is_err());
        }
        assert!(parse(&["--fps"]).is_err());
        assert!(parse(&["--fps", "60", "extra"]).is_err());
    }
}
