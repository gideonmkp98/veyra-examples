use crate::{
    art::Art,
    battle::{Battle, Kind, Kind::*},
    font::text,
};
use veyra::{Canvas, Color as C, Vec2 as V};
const TEAM: [C; 2] = [C::hex(0x54f3ff), C::hex(0xff626f)];
const GOLD: C = C::hex(0xffda87);
const INK: C = C::hex(0x07121f);
const PALE: C = C::hex(0xe3f6f7);
pub const DEPTH: f32 = 0.68;
pub fn project(p: V) -> V {
    V::new(p.x, 360. + p.y * DEPTH)
}
pub fn height(k: Kind) -> f32 {
    match k {
        Kiro => 78.,
        Vesper => 86.,
        Tower => 131.,
        Core => 115.,
        Guard => 38.,
    }
}
fn label(c: &mut Canvas, s: &str, x: f32, y: f32, size: f32, col: C) {
    let x = (x - size * (s.len() as f32 * 6. - 1.) / 2.).round();
    text(c, s, x, y + 2., size, INK);
    text(c, s, x, y, size, col);
}
fn panel(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, col: C) {
    c.fill_rect(x, y + 5., w, h, INK.with_alpha(170));
    c.fill_rect(x, y, w, h, INK.with_alpha(234));
    c.stroke_rect(x, y, w, h, 2., col);
}
fn ring(c: &mut Canvas, p: V, r: f32, col: C) {
    let n = (r * 3.).max(40.) as usize;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        c.fill_rect(
            p.x + a.cos() * r - 1.,
            p.y + a.sin() * r * DEPTH - 1.,
            3.,
            3.,
            col,
        );
    }
}
fn beam(c: &mut Canvas, p: V, q: V, col: C) {
    let n = p.distance_to(q) as usize + 1;
    for i in 0..n {
        let v = p + (q - p) * (i as f32 / n as f32);
        c.fill_rect(v.x - 2., v.y - 2., 5., 5., col);
        c.fill_rect(v.x, v.y, 2., 2., C::WHITE);
    }
}
pub fn hover(m: V, i: usize) -> bool {
    (m.x - (435. + 410. * i as f32)).abs() < 186. && (182. ..562.).contains(&m.y)
}
pub fn menu(c: &mut Canvas, a: &Art, m: V) {
    c.fill_rect(0., 0., 1280., 720., INK.with_alpha(145));
    label(c, "SHARDFALL", 640., 52., 10., GOLD);
    label(c, "KIES JE HELD   /   1 VS 1", 640., 143., 2., PALE);
    for (i, k) in [Kiro, Vesper].into_iter().enumerate() {
        let x = 435. + 410. * i as f32;
        let col = [TEAM[0], C::hex(0xd0a6ff)][i];
        let hot = hover(m, i);
        panel(c, x - 186., 182., 372., 380., if hot { GOLD } else { col });
        c.fill_rect(
            x - 183.,
            186.,
            366.,
            372.,
            col.with_alpha(if hot { 45 } else { 15 }),
        );
        ring(c, V::new(x, 388.), 76., col.with_alpha(100));
        a.sprite(
            c,
            k,
            V::new(x - if i == 0 { 20. } else { -12. }, 423.),
            if hot { 222. } else { 210. },
            i == 1,
            false,
        );
        label(c, k.name(), x, 448., 4., col);
        label(
            c,
            if i == 0 {
                "DUELLIST  /  DICHTBIJ"
            } else {
                "MAGIER  /  AFSTAND"
            },
            x,
            491.,
            2.,
            PALE,
        );
        label(
            c,
            if i == 0 {
                "1  SPEEL KIRO"
            } else {
                "2  SPEEL VESPER"
            },
            x,
            526.,
            2.,
            GOLD,
        );
    }
    label(
        c,
        "VERNIETIG DE RODE TOREN EN DAARNA DE KERN",
        640.,
        608.,
        2.,
        GOLD,
    );
    label(
        c,
        "KLIK OM TE LOPEN   /   RICHT MET DE MUIS   /   Q W E R OM TE VECHTEN",
        640.,
        651.,
        2.,
        PALE,
    );
}
pub fn play(c: &mut Canvas, a: &Art, b: &Battle, paused: bool) {
    let me = &b.units[0];
    for u in &b.units[2..6] {
        if u.alive() {
            ring(
                c,
                project(u.pos),
                if u.kind == Core { 125. } else { u.range },
                TEAM[u.team].with_alpha(if u.kind == Core { 32 } else { 63 }),
            );
        }
    }
    if me.alive() {
        ring(c, project(me.pos), me.range, PALE.with_alpha(60));
        if let Some(p) = b.goal {
            ring(c, project(p), 14., GOLD);
        }
    }
    for fx in &b.effects {
        let p = project(fx.to);
        let col = TEAM[fx.team];
        if fx.pending() {
            ring(c, p, fx.radius, col);
            let t = fx.time / if fx.radius > 100. { 0.85 } else { 0.21 };
            let q = if fx.radius > 100. {
                p - V::new(0., 260. * t)
            } else {
                p + (project(fx.from) - p) * t - V::new(0., 50. * t)
            };
            ring(c, q, 12., GOLD);
            c.fill_rect(q.x - 7., q.y - 7., 14., 14., col);
        } else if fx.radius > 0. {
            ring(c, p, fx.radius * (1. - fx.time * 2.), GOLD);
            ring(c, p, fx.radius, col);
        }
    }
    let mut order: Vec<_> = b.units.iter().filter(|u| u.alive()).collect();
    order.sort_by(|x, y| x.pos.y.total_cmp(&y.pos.y));
    for u in &order {
        let p = project(u.pos);
        let h = height(u.kind);
        let col = TEAM[u.team];
        for j in -7..=7 {
            let r = (1. - (j as f32 / 8.).powi(2)).sqrt() * h * 0.36;
            c.fill_rect(
                p.x - r,
                p.y + j as f32 - 4.,
                2. * r,
                1.,
                INK.with_alpha(130),
            );
        }
        if matches!(u.kind, Kiro | Vesper) {
            ring(c, p, 35., col);
        }
        if u.shield > 0. {
            ring(c, p - V::new(0., 33.), 58., GOLD);
        }
        let bob = if u.moving {
            (b.time * 13.).sin().abs() * 6.
        } else {
            0.
        };
        a.sprite(
            c,
            u.kind,
            p - V::new(0., bob),
            h,
            u.left,
            u.team == 1 && !matches!(u.kind, Kiro | Vesper),
        );
    }
    for fx in &b.effects {
        if fx.radius == 0. {
            beam(
                c,
                project(fx.from) - V::new(0., 35.),
                project(fx.to) - V::new(0., 22.),
                TEAM[fx.team],
            );
        }
    }
    for u in order {
        let p = project(u.pos);
        if u.kind == Guard {
            if u.hp < u.max {
                c.fill_rect(p.x - 14., p.y - 43., 28., 5., INK);
                c.fill_rect(p.x - 13., p.y - 42., 26. * u.hp / u.max, 3., TEAM[u.team]);
            }
            continue;
        }
        let w = 86.;
        let y = p.y - height(u.kind) - 15.;
        c.fill_rect(p.x - w / 2. - 2., y - 2., w + 4., 10., INK);
        c.fill_rect(
            p.x - w / 2.,
            y,
            w * u.hp / u.max,
            6.,
            if u.flash > 0. { C::WHITE } else { TEAM[u.team] },
        );
        if matches!(u.kind, Kiro | Vesper) {
            label(
                c,
                if u.team == 0 { "JIJ" } else { "CPU" },
                p.x,
                y - 18.,
                2.,
                PALE,
            );
        }
    }
    hud(c, b, paused);
}
fn hud(c: &mut Canvas, b: &Battle, paused: bool) {
    let me = &b.units[0];
    let sec = b.time as u32;
    panel(c, 370., 12., 540., 74., GOLD);
    label(
        c,
        &format!("{}  {}", me.kind.name(), b.kills[0]),
        477.,
        27.,
        3.,
        TEAM[0],
    );
    label(
        c,
        &format!("{}  {}", b.kills[1], b.units[1].kind.name()),
        800.,
        27.,
        3.,
        TEAM[1],
    );
    label(
        c,
        &format!("{:02}:{:02}", sec / 60, sec % 60),
        640.,
        28.,
        3.,
        GOLD,
    );
    label(
        c,
        if b.units[3].alive() {
            "DOEL  /  VERNIETIG DE RODE TOREN"
        } else {
            "DOEL  /  BREEK DE RODE KERN"
        },
        640.,
        60.,
        2.,
        PALE,
    );
    panel(c, 195., 574., 890., 128., GOLD);
    let hp = me.hp / me.max;
    c.fill_rect(216., 590., 845., 12., C::hex(0x26374a));
    c.fill_rect(216., 590., 845. * hp, 12., TEAM[0]);
    for (i, (name, total)) in me.kind.skills().iter().enumerate() {
        let x = 216. + 214. * i as f32;
        let cd = me.cd[i];
        let col = if cd > 0. {
            C::hex(0x7890a3)
        } else if i == 3 {
            GOLD
        } else {
            TEAM[0]
        };
        c.fill_rect(x, 614., 202., 46., col.with_alpha(38));
        c.fill_rect(x, 658., 202. * (1. - cd / total), 3., col);
        label(c, ["Q", "W", "E", "R"][i], x + 24., 626., 3., col);
        label(c, name, x + 96., 630., 2., PALE);
        if cd > 0. {
            label(
                c,
                &format!("{}", cd.ceil() as i32),
                x + 178.,
                630.,
                2.,
                GOLD,
            );
        }
    }
    label(
        c,
        "KLIK  LOPEN   /   SPATIE  STOP   /   P  HULP   /   ESC  MENU",
        640.,
        675.,
        2.,
        PALE,
    );
    if !me.alive() {
        label(
            c,
            &format!("TERUG IN {} S", me.respawn.ceil()),
            640.,
            535.,
            3.,
            GOLD,
        );
    }
    if let Some(team) = b.winner() {
        panel(c, 354., 252., 572., 184., GOLD);
        label(
            c,
            if team == 0 { "GEWONNEN" } else { "VERLOREN" },
            640.,
            296.,
            6.,
            TEAM[team],
        );
        label(c, "ENTER  /  OPNIEUW SPELEN", 640., 382., 2., PALE);
    } else if paused {
        panel(c, 245., 183., 790., 352., GOLD);
        label(c, "PAUZE", 640., 214., 5., GOLD);
        let skills = if me.kind == Kiro {
            [
                "Q  SLA VOOR JE",
                "W  BLOKKEER 75% SCHADE",
                "E  SPRING EN RAAK VIJANDEN",
                "R  RAAK ALLES OM JE HEEN",
            ]
        } else {
            [
                "Q  VUURBAL OP JE CURSOR",
                "W  HERSTEL 135 HP",
                "E  TELEPORTEER",
                "R  LAAT EEN METEOOR VALLEN",
            ]
        };
        for (i, s) in skills.iter().enumerate() {
            label(c, s, 640., 277. + 28. * i as f32, 2., TEAM[0]);
        }
        label(
            c,
            "BASISAANVALLEN GAAN AUTOMATISCH BINNEN DE WITTE RING",
            640.,
            406.,
            2.,
            PALE,
        );
        label(
            c,
            "VOLG JE TROEPEN EN HERSTEL BIJ JE BLAUWE KERN",
            640.,
            437.,
            2.,
            PALE,
        );
        label(
            c,
            "P  VERDER    /    F11  VOLLEDIG SCHERM",
            640.,
            489.,
            2.,
            GOLD,
        );
    }
}
