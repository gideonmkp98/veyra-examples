use crate::{
    art::*,
    game::{Kind, Phase, State},
};
use veyra::{Canvas, Color};
const WHITE: u32 = 0xE2E9DF;
const MUTED: u32 = 0x81968F;
const MINT: u32 = 0x8ED6B2;
const AMBER: u32 = 0xEDBD73;

pub fn background(c: &mut Canvas) {
    c.clear(Color::hex(0x0B151A));
    // The entire asphalt/light layer is generated once and cached.
    for y in 64..367 {
        for x in 18..623 {
            let glow = (1. - ((x as f32 - 320.).hypot((y as f32 - 210.) * 1.3) / 330.)).max(0.);
            let noise = ((x * 73 + y * 131) % 13) as u32;
            let shade = 17 + (glow * 10.) as u32 + noise / 3;
            c.set_pixel(
                x as isize,
                y as isize,
                Color::hex(((shade + 1) << 16) | ((shade + 12) << 8) | (shade + 15)),
            );
        }
    }
    for y in (70..366).step_by(32) {
        line(c, (19., y as f32), (621., y as f32), 0x293A3D);
    }
    for x in (24..622).step_by(40) {
        line(c, (x as f32, 65.), (x as f32, 366.), 0x253639);
    }
    // Worn parking-bay markings are floor paint, not solid obstacles.
    for x in [60., 140., 220., 420., 500., 580.] {
        rect(c, x, 88., 2., 49., 0x677064);
        rect(c, x, 293., 2., 49., 0x677064);
        rect(c, x - 1., 108., 4., 5., 0x253639);
        rect(c, x - 1., 317., 4., 7., 0x253639);
    }
    line(c, (60., 136.), (220., 136.), 0x677064);
    line(c, (420., 293.), (582., 293.), 0x677064);
    for y in (77..358).step_by(22) {
        rect(c, 317., y as f32, 3., 10., 0x676E54);
    }
    for i in 0..55 {
        let x = 28. + ((i * 97) % 578) as f32;
        let y = 73. + ((i * 53) % 279) as f32;
        rect(c, x, y, 3., 1., 0x4A5550);
    }
    c.stroke_rect(17., 63., 607., 305., 2., Color::hex(0x526158));
    for x in (22..620).step_by(14) {
        rect(c, x as f32, 60., 6., 3., 0x9C9967);
        rect(c, x as f32, 368., 6., 3., 0x9C9967);
    }
    for (x, y) in [(18., 64.), (614., 64.), (18., 356.), (614., 356.)] {
        rect(c, x, y, 9., 10., 0x4C635B);
        rect(c, x + 2., y + 2., 5., 3., MINT);
    }
    text(c, "NORTH / QUARANTINE", 34., 72., 1., MUTED);
    text(c, "05", 569., 306., 4., 0x50605A);
    text(c, "EVAC ZONE", 533., 340., 1., MUTED);
    c.stroke_rect(271., 187., 98., 61., 1., Color::hex(0x4D6B61));
    for (a, b) in [
        ((279., 196.), (290., 196.)),
        ((279., 196.), (279., 207.)),
        ((360., 239.), (349., 239.)),
        ((360., 239.), (360., 228.)),
    ] {
        line(c, a, b, MINT);
    }
    text(c, "SIGNAL LOST", 287., 255., 1., 0x526B61);
}
pub fn draw(c: &mut Canvas, s: &State, fps: &str) {
    for p in &s.pickups {
        let pulse = if (s.time * 5.).sin() > 0. {
            0x355D4B
        } else {
            0x2A493C
        };
        disc(c, p.pos.x, p.pos.y, 10, pulse);
        rect(c, p.pos.x - 5., p.pos.y - 5., 10., 10., 0x9BD0AC);
        rect(c, p.pos.x - 1., p.pos.y - 3., 2., 6., 0x254338);
        rect(c, p.pos.x - 3., p.pos.y - 1., 6., 2., 0x254338);
    }
    for b in &s.bullets {
        let tail = b.pos.sub(b.velocity.unit().scale(7.));
        line(c, (tail.x, tail.y), (b.pos.x, b.pos.y), AMBER);
        rect(c, b.pos.x, b.pos.y, 2., 2., WHITE);
    }
    let mut order: Vec<(f32, Option<usize>)> = s
        .enemies
        .iter()
        .enumerate()
        .map(|(i, e)| (e.pos.y, Some(i)))
        .collect();
    order.push((s.player.y, None));
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, index) in order {
        if let Some(i) = index {
            let e = &s.enemies[i];
            let (x, y) = (e.pos.x, e.pos.y);
            let r = e.kind.radius();
            let color = if e.flash > 0. { WHITE } else { e.kind.color() };
            disc(c, x + 2., y + 3., r as i32, 0x101E23);
            let walk = (s.time * 7. + i as f32).sin() * 2.;
            rect(c, x - 4., y + 2. + walk, 3., 5., 0x3D4D44);
            rect(c, x + 2., y + 2. - walk, 3., 5., 0x3D4D44);
            rect(
                c,
                x - r + 2.,
                y - r + 2.,
                r * 2. - 3.,
                r + 4.,
                tint(color, 0.65),
            );
            rect(c, x - 4., y - r - 3., 8., 7., color);
            rect(c, x - 3., y - r, 2., 1., 0x24352A);
            rect(c, x + 2., y - r, 2., 1., 0x24352A);
            let dir = s.player.sub(e.pos).unit();
            for side in [-1., 1.] {
                line(
                    c,
                    (x + side * r, y - 2.),
                    (x + side * r + dir.x * 5., y - 2. + dir.y * 5.),
                    color,
                );
            }
            if matches!(e.kind, Kind::Brute) {
                for n in 0..e.hp {
                    rect(c, x - 5. + n as f32 * 4., y - 18., 3., 2., 0xD5A9C6);
                }
            }
        } else {
            let (x, y) = (s.player.x, s.player.y);
            let dir = s.aim.sub(s.player).unit();
            disc(c, x + 2., y + 5., 8, 0x0D1A20);
            rect(c, x - 5., y + 1., 4., 7., 0x667F86);
            rect(c, x + 2., y + 1., 4., 7., 0x667F86);
            let color = if s.hurt > 0. && (s.time * 15.).sin() > 0. {
                0xF5C4AB
            } else {
                0x72A7B2
            };
            rect(c, x - 6., y - 7., 12., 11., color);
            rect(c, x - 3., y - 6., 6., 9., 0x365966);
            rect(c, x - 4., y - 12., 8., 7., 0xD6B48D);
            rect(c, x - 5., y - 14., 10., 4., 0xA7BEC0);
            line(
                c,
                (x + dir.x * 6., y - 2. + dir.y * 6.),
                (x + dir.x * 15., y - 2. + dir.y * 15.),
                0xD3D7C2,
            );
            line(
                c,
                (x + dir.x * 6. + 1., y - 1. + dir.y * 6.),
                (x + dir.x * 15. + 1., y - 1. + dir.y * 15.),
                0x455356,
            );
            if s.muzzle > 0. {
                disc(c, x + dir.x * 19., y - 2. + dir.y * 19., 4, AMBER);
                disc(c, x + dir.x * 19., y - 2. + dir.y * 19., 2, WHITE);
            }
            if s.reload > 0. {
                rect(c, x - 9., y - 23., 18., 2., 0x354A4C);
                rect(c, x - 9., y - 23., 18. * (1. - s.reload / 1.1), 2., AMBER);
            }
        }
    }
    for p in &s.particles {
        rect(
            c,
            p.pos.x,
            p.pos.y,
            2.,
            2.,
            tint(p.color, (p.life / 0.3).clamp(0., 1.)),
        );
    }
    if s.phase == Phase::Playing && !s.paused {
        let (x, y) = (s.aim.x, s.aim.y);
        if (20. ..620.).contains(&x) && (65. ..366.).contains(&y) {
            for (a, b) in [
                ((x - 8., y), (x - 3., y)),
                ((x + 3., y), (x + 8., y)),
                ((x, y - 8.), (x, y - 3.)),
                ((x, y + 3.), (x, y + 8.)),
            ] {
                line(c, a, b, AMBER);
            }
        }
    }
    if s.hurt > 0. {
        c.stroke_rect(18., 64., 605., 303., 2., Color::hex(0xB47764));
    }
    hud(c, s, fps);
    if s.phase == Phase::Title {
        panel(
            c,
            "DEAD SIGNAL",
            "SURVIVE UNTIL THE RADIO COMES BACK",
            &[
                "WASD / ARROWS    MOVE",
                "MOUSE + LEFT CLICK    AIM AND FIRE",
                "R    RELOAD    /    SHIFT    SPRINT",
                "GREEN CROSS    RESTORE HEALTH",
                "CLEAR 5 WAVES TO SECURE THE ZONE",
                "P    PAUSE    /    ESC    EXIT",
            ],
            "ENTER / START SURVIVING",
        );
    } else if s.phase == Phase::Won {
        panel(
            c,
            "SIGNAL RESTORED",
            "FIVE WAVES. ONE SURVIVOR.",
            &[
                &format!("SCORE {} / ELIMINATED {}", s.score, s.kills),
                "THE QUARANTINE ZONE IS SECURE.",
                "YOUR EXTRACTION IS ON ITS WAY.",
            ],
            "ENTER / PLAY AGAIN",
        );
    } else if s.phase == Phase::Lost {
        panel(
            c,
            "SIGNAL FLATLINE",
            "THE HORDE OVERRAN YOUR POSITION",
            &[
                &format!("WAVE {} / SCORE {}", s.wave, s.score),
                "KEEP MOVING. RELOAD BEFORE THEY CLOSE IN.",
                "SPRINT TO CREATE SPACE. COLLECT MEDKITS.",
            ],
            "ENTER / TRY AGAIN",
        );
    } else if s.paused {
        panel(
            c,
            "PAUSED",
            "TAKE A BREATH",
            &["THE HORDE CAN WAIT."],
            "P / CONTINUE",
        );
    }
}
fn hud(c: &mut Canvas, s: &State, fps: &str) {
    rect(c, 0., 0., 640., 58., 0x0B151A);
    rect(c, 18., 57., 605., 1., 0x344D48);
    text(c, "DEAD SIGNAL", 18., 12., 2., WHITE);
    text(c, "VEYRA / SURVIVAL EXPERIMENT", 19., 32., 1., MUTED);
    text(c, &format!("WAVE {:02}/05", s.wave), 266., 13., 1., MINT);
    text(
        c,
        &format!("HOSTILES {:02}", s.enemies.len() + s.to_spawn as usize),
        266.,
        30.,
        1.,
        MUTED,
    );
    text(c, &format!("SCORE {:05}", s.score), 400., 13., 1., AMBER);
    text(c, fps, 400., 30., 1., MUTED);
    text(c, "HEALTH", 19., 44., 1., MUTED);
    rect(c, 64., 44., 100., 5., 0x2E3E3D);
    rect(
        c,
        64.,
        44.,
        s.health as f32,
        5.,
        if s.health > 30 { MINT } else { 0xD58F74 },
    );
    text(c, "SPRINT", 184., 44., 1., MUTED);
    rect(c, 229., 44., 60., 5., 0x2E3E3D);
    rect(c, 229., 44., s.stamina * 0.6, 5., 0x76A4AC);
    text(
        c,
        if s.reload > 0. {
            "RELOADING"
        } else {
            "MAGAZINE"
        },
        499.,
        44.,
        1.,
        MUTED,
    );
    text(c, &format!("{:02}/12", s.ammo), 568., 43., 1., AMBER);
    if s.phase == Phase::Playing && s.waiting > 0. && !s.paused {
        rect(c, 205., 71., 230., 19., 0x152B2D);
        text(
            c,
            &format!(
                "WAVE {} IN {} / +10 HP BETWEEN WAVES",
                s.wave + 1,
                s.waiting.ceil() as u32
            ),
            211.,
            77.,
            1.,
            MINT,
        );
    }
    rect(c, 0., 377., 640., 23., 0x0B151A);
    text(
        c,
        "WASD MOVE / MOUSE AIM / LMB FIRE / R RELOAD",
        18.,
        385.,
        1.,
        MUTED,
    );
    text(c, "SHIFT SPRINT / P PAUSE", 425., 385., 1., MUTED);
}
fn panel(c: &mut Canvas, title: &str, subtitle: &str, lines: &[&str], action: &str) {
    rect(c, 107., 106., 432., 239., 0x071116);
    rect(c, 101., 100., 432., 239., 0x12262B);
    c.stroke_rect(101., 100., 432., 239., 1., Color::hex(0x608879));
    rect(c, 101., 100., 432., 3., MINT);
    text(c, "TRANSMISSION / 005", 123., 117., 1., MINT);
    text(c, title, 123., 139., 3., WHITE);
    text(c, subtitle, 124., 171., 1., AMBER);
    for (i, value) in lines.iter().enumerate() {
        text(c, value, 124., 198. + i as f32 * 16., 1., MUTED);
    }
    rect(c, 122., 309., 388., 18., 0x24453F);
    text(c, action, 134., 315., 1., MINT);
}
