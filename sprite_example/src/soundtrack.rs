use std::f32::consts::TAU;
use veyra::{Audio, Settings, Sound};

const RATE: usize = 44100;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Cue {
    Herb,
    Crystal,
    Fish,
}

pub(crate) struct Soundtrack {
    audio: Audio,
    herb: Sound,
    crystal: Sound,
    fish: Sound,
}

impl Soundtrack {
    pub fn new(mut audio: Audio, settings: &Settings) -> Result<Self, String> {
        audio.apply_settings(settings);
        audio.play_music(&theme()?, true);
        Ok(Self {
            audio,
            herb: chime(&[76, 83], 0.07, 0.22, 0.12)?,
            crystal: chime(&[55, 86, 93], 0.035, 0.35, 0.55)?,
            fish: chime(&[67, 72, 76, 79], 0.062, 0.2, 0.2)?,
        })
    }

    pub fn apply(&mut self, settings: &Settings) {
        self.audio.apply_settings(settings);
    }

    pub fn play(&mut self, cue: Cue) {
        self.audio.play_sfx(match cue {
            Cue::Herb => &self.herb,
            Cue::Crystal => &self.crystal,
            Cue::Fish => &self.fish,
        });
    }
}

fn pluck(buffer: &mut [f32], note: u8, level: f32, brightness: f32) {
    let hz = 440.0 * 2.0_f32.powf((note as f32 - 69.) / 12.);
    let length = buffer.len() as f32;
    for (i, sample) in buffer.iter_mut().enumerate() {
        let t = i as f32 / RATE as f32;
        let phase = TAU * hz * t;
        let envelope = (t * 180.).min(1.) * (1. - i as f32 / length).powi(3);
        *sample += level * envelope * (phase.sin() + brightness * (phase * 2.01).sin());
    }
}

fn chime(notes: &[u8], spacing: f32, duration: f32, brightness: f32) -> Result<Sound, String> {
    let step = (spacing * RATE as f32) as usize;
    let len = (duration * RATE as f32) as usize;
    let mut samples = vec![0.; len + (notes.len() - 1) * step];
    for (i, &note) in notes.iter().enumerate() {
        pluck(
            &mut samples[i * step..i * step + len],
            note,
            0.12,
            brightness,
        );
    }
    Sound::from_samples(1, RATE as u32, samples)
}

fn theme() -> Result<Sound, String> {
    let bars = [
        (48, [64, 67, 72, 0, 71, 67, 64, 0]),
        (45, [60, 64, 69, 72, 0, 76, 72, 0]),
        (41, [65, 69, 72, 0, 74, 72, 69, 0]),
        (43, [62, 67, 71, 74, 0, 71, 67, 0]),
        (48, [76, 0, 74, 72, 67, 64, 67, 0]),
        (45, [69, 72, 76, 0, 79, 76, 72, 0]),
        (41, [77, 76, 72, 69, 0, 65, 69, 0]),
        (43, [71, 74, 67, 0, 62, 67, 71, 0]),
    ];
    let step = RATE * 3 / 10;
    let mut samples = vec![0.; bars.len() * 8 * step];
    for (bar, (bass, melody)) in bars.into_iter().enumerate() {
        let start = bar * 8 * step;
        for offset in [0, 4] {
            let at = start + offset * step;
            pluck(&mut samples[at..at + 4 * step], bass, 0.07, 0.3);
        }
        for (i, note) in melody.into_iter().enumerate() {
            if note != 0 {
                let at = start + i * step;
                pluck(&mut samples[at..at + 2 * step], note, 0.055, 0.14);
            }
        }
    }
    Sound::from_samples(1, RATE as u32, samples)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn music_continues_under_three_overlapping_effects() {
        let (audio, mut output) = Audio::offline();
        let mut track = Soundtrack::new(audio, &Settings::default()).unwrap();
        for cue in [Cue::Herb, Cue::Crystal, Cue::Fish] {
            track.play(cue);
        }
        assert_eq!(track.audio.active_sfx(), 3);
        assert!(output.by_ref().take(RATE * 2).any(|s| s.abs() > 0.12));
        output.by_ref().take(RATE * 2).for_each(drop);
        assert_eq!(track.audio.active_sfx(), 0);
        assert!(track.audio.music_playing());
        assert!(output.take(RATE).any(|s| s.abs() > 0.01));
    }
}
