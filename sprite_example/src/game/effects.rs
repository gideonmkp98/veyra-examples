use super::*;
use veyra::{Lighting2D, ParticleConfig, ParticleEmitter, PointLight};

pub(super) fn sparks() -> ParticleEmitter {
    ParticleEmitter::new(
        64,
        ParticleConfig {
            direction: -std::f32::consts::FRAC_PI_2,
            spread: 2.4,
            speed: (24., 54.),
            acceleration: Vec2::DOWN * 96.,
            lifetime: (0.25, 0.6),
            start_size: 2.,
            end_size: 0.,
            ..Default::default()
        },
    )
}

impl State {
    pub(super) fn collect(&mut self, cue: Cue, (x, y): (f32, f32)) {
        self.cue = Some(cue);
        self.sparks.position = Vec2::new(x, y);
        self.sparks.config.start_color = match cue {
            Cue::Crystal => Color::hex(0x71eaff),
            Cue::Fish => Color::WHITE,
            Cue::Herb => Color::hex(0xd0ff79),
        };
        self.sparks.burst(14);
    }
}

impl Village {
    pub(super) fn light_world(&mut self, camera: &Camera2D) {
        let hour = self.state.calendar.day_fraction() as f32 * 24.;
        let night = (((hour - 12.).abs() - 5.) / 3.).clamp(0., 1.);
        if night == 0. {
            return;
        }
        let tint = Lighting2D::ambient_between(Color::WHITE, Color::rgb(104, 126, 172), night);
        let lamp = Color::rgba(255, 207, 123, (night * 108.) as u8);
        let player = Vec2::new(self.state.x, self.state.y);
        let (x, y) = self.world.chest;
        let lights = [
            PointLight::new(player, 76., lamp),
            PointLight::new(
                Vec2::new(x, y + 12.),
                52.,
                lamp.with_alpha((night * 68.) as u8),
            ),
        ];
        self.lighting.apply(
            &mut self.frame,
            Some(camera),
            tint,
            &lights,
            &self.world.obstacles,
        );
    }
}

#[test]
fn lamps_light_the_player_at_night_and_leave_daylight_unchanged() {
    let mut v = Village::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap();
    let camera = v.camera;
    v.frame.clear(Color::WHITE);
    let daylight = v.frame.pixels.clone();
    v.light_world(&camera);
    assert_eq!(v.frame.pixels, daylight);
    v.state.calendar.set_time(1, 23, 0).unwrap();
    v.light_world(&camera);
    let p = camera.world_to_screen(Vec2::new(v.state.x, v.state.y));
    let center = v.frame.pixels[p.y as usize * v.frame.width + p.x as usize];
    assert!(center > v.frame.pixels[0]);
    assert!(v.frame.pixels[0] < daylight[0]);
}
