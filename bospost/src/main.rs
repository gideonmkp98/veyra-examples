#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod round;
mod village;
use round::*;
use veyra::{
    Canvas, Color, Game, Input, Key, TextRenderMode, TextStyle, Vec2 as V, WindowConfig,
    measure_text, run_game,
};
use village::{H, Village, W};

const INK: Color = Color::hex(0x201c34);
const NIGHT: Color = Color::hex(0x352e4a);
const PAPER: Color = Color::hex(0xfff3cf);
const GOLD: Color = Color::hex(0xffc857);
const MINT: Color = Color::hex(0x79efd1);
const CORAL: Color = Color::hex(0xff8774);

struct GameState {
    village: Village,
    screen: Canvas,
    round: Round,
    seed: u32,
    best: Option<f32>,
}
fn text(c: &mut Canvas, s: &str, x: f32, y: f32, scale: u32, color: Color) {
    let style = TextStyle::new(color)
        .with_scale(scale)
        .with_render_mode(TextRenderMode::Pixel);
    let w = measure_text(s, style).x;
    c.draw_text_styled(s, V::new((x - w / 2.).round(), y), style);
}
fn panel(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: Color) {
    c.fill_rect(x + 2., y + 3., w, h, INK.with_alpha(140));
    c.fill_rect(x, y, w, h, INK);
    c.fill_rect(x + 2., y + 2., w - 4., h - 4., col);
}
impl GameState {
    fn new() -> Result<Self, String> {
        Ok(Self {
            village: Village::load()?,
            screen: Canvas::new(W, H),
            round: Round::new(44),
            seed: 44,
            best: None,
        })
    }
    fn render(&mut self) {
        let r = &self.round;
        let c = &mut self.screen;
        self.village.draw(c, r);
        let width = W as f32;
        let goal = r.goal();
        let bob = (r.time * 5.).sin().round() * 2.;
        if r.phase == Phase::Running {
            for (i, p) in DOORS.iter().enumerate() {
                let active = r.target() == Some(i);
                let bg = if active { GOLD } else { NIGHT };
                panel(c, p.x - 33., p.y - 104., 66., 15., bg);
                text(
                    c,
                    NAMES[i],
                    p.x,
                    p.y - 100.,
                    1,
                    if active { INK } else { PAPER },
                );
            }
            c.stroke_rect(goal.x - 18., goal.y - 8., 36., 16., 2., GOLD);
            if r.carrying {
                c.draw_sprite(
                    &self.village.store,
                    self.village.mail[4],
                    goal - V::new(0., 10. + bob),
                    false,
                );
            } else {
                c.draw_sprite(
                    &self.village.store,
                    self.village.mail[0],
                    HOME - V::new(0., 40. + bob),
                    false,
                );
            }
            if r.notice > 0. {
                let x = r.position.x.clamp(52., width - 52.);
                let y = r.position.y - if r.carrying { 77. } else { 53. };
                panel(c, x - 46., y, 92., 17., NIGHT);
                text(
                    c,
                    r.message,
                    x,
                    y + 5.,
                    1,
                    if r.grace > 0. { CORAL } else { MINT },
                );
            }
        }
        c.fill_rect(0., 0., width, 32., INK);
        c.fill_rect(0., 30., width, 2., GOLD);
        c.draw_sprite(
            &self.village.store,
            self.village.mail[4],
            V::new(22., 29.),
            false,
        );
        text(c, "BOSPOST", 85., 7., 2, GOLD);
        text(
            c,
            &format!("{} / {} BEZORGD", r.delivered, TOTAL),
            190.,
            11.,
            1,
            PAPER,
        );
        let instruction = if r.delivered == TOTAL {
            "Route voltooid".to_owned()
        } else if let Some(i) = r.target() {
            format!("Bezorg bij {}", NAMES[i])
        } else {
            "Haal je pakje op".to_owned()
        };
        text(c, &instruction, 316., 11., 1, MINT);
        text(c, "SPRINT", 414., 6., 1, PAPER);
        c.fill_rect(384., 18., 60., 5., NIGHT);
        c.fill_rect(
            384.,
            18.,
            (60. * (1. - r.cooldown / COOLDOWN)).round(),
            5.,
            MINT,
        );
        text(
            c,
            &format!("{:02} s", r.remaining.ceil() as u32),
            498.,
            7.,
            2,
            if r.remaining <= 10. { CORAL } else { PAPER },
        );
        c.fill_rect(0., 326., width, 26., INK);
        text(
            c,
            "WASD / PIJLEN   lopen       SPATIE   sprint       P   pauze       ESC   sluiten",
            272.,
            335.,
            1,
            PAPER,
        );
        if r.phase != Phase::Running {
            c.fill_rect(0., 32., width, 294., INK.with_alpha(88));
            panel(c, 131., 96., 282., 160., NIGHT);
            c.fill_rect(139., 104., 266., 2., GOLD);
            let (title, action) = match r.phase {
                Phase::Ready => ("BOSPOST", "ENTER   START DE RONDE"),
                Phase::Paused => ("PAUZE", "P   VERDER"),
                Phase::Won => ("ALLES BEZORGD!", "ENTER   NIEUWE RONDE"),
                Phase::Lost => ("TIJD VOORBIJ", "ENTER   OPNIEUW"),
                Phase::Running => unreachable!(),
            };
            text(c, title, 272., 115., 2, GOLD);
            if matches!(r.phase, Phase::Ready | Phase::Paused) {
                text(
                    c,
                    "Breng 8 pakjes rond in 60 seconden.",
                    272.,
                    144.,
                    1,
                    PAPER,
                );
                text(c, "Loop naar het pakje op het plein.", 272., 160., 1, PAPER);
                text(
                    c,
                    "Volg daarna de brief naar de juiste deur.",
                    272.,
                    173.,
                    1,
                    PAPER,
                );
                text(
                    c,
                    "Sprint door slijm of verlies 3 seconden!",
                    272.,
                    194.,
                    1,
                    CORAL,
                );
            } else {
                text(
                    c,
                    &format!(
                        "Bezorgd  {} / {}      Geraakt  {}x",
                        r.delivered, TOTAL, r.hits
                    ),
                    272.,
                    149.,
                    1,
                    PAPER,
                );
                text(
                    c,
                    &format!("Tijd over   {:.1} s", r.remaining),
                    272.,
                    168.,
                    1,
                    MINT,
                );
                if let Some(best) = self.best {
                    text(
                        c,
                        &format!("Beste ronde   {:.1} s over", best),
                        272.,
                        191.,
                        1,
                        GOLD,
                    );
                }
            }
            c.fill_rect(166., 216., 212., 24., GOLD);
            text(c, action, 272., 224., 1, INK);
        }
    }
}
impl Game for GameState {
    fn update(&mut self, dt: f32, input: &Input) {
        let pressed = |key| input.is_key_just_pressed(key);
        if pressed(Key::P) {
            self.round.phase = match self.round.phase {
                Phase::Paused => Phase::Running,
                Phase::Running => Phase::Paused,
                other => other,
            };
            return;
        }
        if pressed(Key::Enter)
            && matches!(self.round.phase, Phase::Ready | Phase::Won | Phase::Lost)
        {
            self.seed = self.seed.wrapping_add(1);
            self.round = Round::new(self.seed);
            self.round.phase = Phase::Running;
        }
        let held = |a, b| i32::from(input.is_key_down(a) || input.is_key_down(b)) as f32;
        let dir = V::new(
            held(Key::D, Key::Right) - held(Key::A, Key::Left),
            held(Key::S, Key::Down) - held(Key::W, Key::Up),
        );
        self.round
            .step(dt, dir, pressed(Key::Space), &self.village.blocks);
        if self.round.phase == Phase::Won {
            self.best = Some(self.best.unwrap_or(0.).max(self.round.remaining));
        }
    }
    fn draw(&mut self, canvas: &mut Canvas) {
        self.render();
        self.screen.present_to(canvas, INK);
    }
}
fn main() -> Result<(), String> {
    let app = GameState::new()?;
    run_game(
        WindowConfig::new("Bospost | Veyra", (W * 2) as u32, (H * 2) as u32),
        app,
    );
    Ok(())
}

#[cfg(test)]
mod tests;
