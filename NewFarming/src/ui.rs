use crate::{
    art::Art,
    farm::*,
    menu::{Action, Menu},
};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use veyra::{Canvas, Color, PixelViewport};
const INK: u32 = 0x102c38;
const WHITE: u32 = 0xfffbee;
const MINT: u32 = 0x96f4ca;
const GOLD: u32 = 0xffd675;
const DIM: u32 = 0xabc6c8;
pub type Cursor = (i32, i32);
pub fn inside((x, y): Cursor, a: i32, b: i32, w: i32, h: i32) -> bool {
    (a..a + w).contains(&x) && (b..b + h).contains(&y)
}
fn pill(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32, k: u32) {
    for j in 0..h {
        let d = (r - 1 - j.min(h - 1 - j)).max(0);
        let pad = r - ((r * r - d * d) as f32).sqrt().round() as i32;
        c.fill_rect(
            (x + pad) as _,
            (y + j) as _,
            (w - 2 * pad) as _,
            1.,
            Color::hex(k),
        );
    }
}
fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    pill(c, x, y + 2, w, h, 7, 0x195060);
    pill(c, x, y, w, h, 7, INK);
}
pub struct Label(i32, i32, f32, u32, String);
pub fn labels(c: &mut Canvas, v: PixelViewport, font: &FontRef<'_>, list: Vec<Label>) {
    let scale = v.width as f32 / 432.;
    for Label(x, y, size, k, text) in list {
        let face = font.as_scaled(PxScale::from(size * scale));
        let width: f32 = text
            .chars()
            .map(|ch| face.h_advance(face.glyph_id(ch)))
            .sum();
        let mut px = (x as f32 * scale + v.left as f32 - width / 2.).round();
        let py = (y as f32 * scale + v.top as f32 + (face.ascent() + face.descent()) / 2.).round();
        for ch in text.chars() {
            let mut g = face.scaled_glyph(ch);
            g.position = point(px, py);
            px += face.h_advance(g.id);
            if let Some(o) = font.outline_glyph(g) {
                let p = o.px_bounds().min;
                o.draw(|i, j, a| {
                    c.set_pixel(
                        p.x as isize + i as isize,
                        p.y as isize + j as isize,
                        Color::hex(k).with_alpha((255. * a) as _),
                    )
                });
            }
        }
    }
}
pub fn hud(c: &mut Canvas, a: &Art, f: &Farm, m: Cursor, menu: &Menu) -> Vec<Label> {
    let mut list = vec![];
    macro_rules! txt {
        ($x:expr,$y:expr,$s:expr,$k:expr,$t:expr) => {
            list.push(Label($x, $y, $s as f32, $k, $t.to_string()))
        };
    }
    let buttons = menu.buttons(f.mode);
    if !buttons.is_empty() {
        let title = f.mode == Mode::Title;
        c.fill_rect(
            0.,
            0.,
            432.,
            240.,
            Color::hex(0x062335).with_alpha(if title { 93 } else { 162 }),
        );
        panel(c, 125, 24, 182, 192);
        match f.mode {
            Mode::Title => {
                pill(c, 206, 34, 20, 20, 10, GOLD);
                for i in 0..4 {
                    pill(c, 204, 44 + 3 * i, 24, 2, 1, INK);
                }
                txt!(216, 65, 23, WHITE, "G E T I J");
                txt!(
                    216,
                    81,
                    6.6,
                    MINT,
                    if menu.session {
                        format!("Haven {}   ·   {}", f.day + 1, PORTS[f.day])
                    } else {
                        "Eén eiland   ·   Zes havens".to_string()
                    }
                );
            }
            Mode::Pause => {
                for x in [209, 219] {
                    pill(c, x, 37, 5, 16, 2, GOLD);
                }
                txt!(216, 66, 15, WHITE, "Gepauzeerd");
                txt!(
                    216,
                    81,
                    7,
                    MINT,
                    format!("{}   ·   {} goud", PORTS[f.day], f.coins)
                );
            }
            Mode::Options => {
                txt!(216, 43, 14, WHITE, "Instellingen");
                txt!(
                    216,
                    55,
                    6.4,
                    if menu.saved { DIM } else { GOLD },
                    if menu.saved {
                        "Wijzigingen worden automatisch bewaard"
                    } else {
                        "Opslaan mislukt · alleen deze sessie"
                    }
                );
                txt!(216, 168, 7, GOLD, "F11    ·    Wissel volledig scherm");
            }
            Mode::Help => {
                txt!(216, 44, 14, WHITE, "Zo speel je");
                for (j, (heading, body)) in [
                    (
                        "ZAAIEN   ·   1 – 4",
                        "Kies een zaadje en sleep over lege aarde.",
                    ),
                    (
                        "WATER GEVEN",
                        "Klik op een plant om de groei te versnellen.",
                    ),
                    ("OOGSTEN", "Sleep over rijpe gewassen. De boot laadt zelf."),
                    ("WERKPLAATS   ·   B", "Koop upgrades met je verdiende goud."),
                ]
                .iter()
                .enumerate()
                {
                    let y = 66 + j as i32 * 26;
                    txt!(216, y, 6.3, MINT, heading);
                    txt!(216, y + 10, 7, WHITE, body);
                }
                txt!(216, 165, 6.5, GOLD, "Rechtsklik wist de wachtrij.");
            }
            Mode::Quit => {
                txt!(216, 67, 13, WHITE, "Getij afsluiten?");
                txt!(
                    216,
                    94,
                    7.5,
                    GOLD,
                    if menu.session {
                        "Je ronde wordt niet opgeslagen."
                    } else {
                        "Je instellingen blijven bewaard."
                    }
                );
            }
            Mode::Restart => {
                txt!(216, 67, 13, WHITE, "Nieuwe ronde?");
                txt!(216, 91, 7.5, GOLD, "Je verliest de huidige ronde");
                txt!(216, 102, 7.5, GOLD, "en alle gekochte upgrades.");
            }
            _ => {}
        }
        let prefs = menu.settings;
        for (i, b) in buttons.iter().enumerate() {
            let focus = menu.selected == i;
            let bg = if focus {
                if matches!(b.action, Action::Reset | Action::Exit) {
                    0xff997c
                } else {
                    MINT
                }
            } else {
                0x214452
            };
            pill(c, 139, b.y, 154, 20, 5, bg);
            let fg = if focus { INK } else { WHITE };
            if let Action::Change(row) = b.action {
                let toggle = |v: bool| if v { "Aan" } else { "Uit" };
                let value = match row {
                    0 => if prefs.fit { "Passend" } else { "Pixelvast" }.to_string(),
                    1 => prefs.fps.to_string(),
                    2 => toggle(prefs.effects).to_string(),
                    _ => toggle(prefs.hints).to_string(),
                };
                txt!(188, b.y + 10, 7.3, fg, b.text);
                pill(c, 238, b.y + 3, 50, 14, 4, INK);
                txt!(263, b.y + 10, 7, if focus { GOLD } else { MINT }, value);
            } else {
                txt!(216, b.y + 10, 8.2, fg, b.text);
            }
        }
        if matches!(f.mode, Mode::Title | Mode::Pause) {
            txt!(216, 201, 6.6, DIM, "F11   ·   Volledig scherm");
        }
        return list;
    }
    panel(c, 8, 8, 87, 26);
    pill(c, 14, 13, 16, 16, 8, GOLD);
    for i in 0..3 {
        pill(c, 12, 21 + i * 3, 20, 2, 1, INK);
    }
    txt!(49, 21, 10, WHITE, "GETIJ");
    pill(c, 68, 13, 1, 16, 0, 0x42606a);
    txt!(81, 21, 7, MINT, format!("{}/6", f.day + 1));
    panel(c, 102, 8, 57, 26);
    pill(c, 109, 14, 14, 14, 7, 0xe39c42);
    pill(c, 109, 13, 14, 14, 7, GOLD);
    pill(c, 114, 16, 4, 8, 2, 0xe39c42);
    txt!(140, 21, 9, WHITE, f.coins);
    panel(c, 176, 8, 215, 26);
    txt!(212, 17, 7.5, WHITE, PORTS[f.day]);
    txt!(212, 26, 5.9, GOLD, format!("+{} tijbonus", f.bonus()));
    pill(c, 247, 13, 1, 16, 0, 0x42606a);
    let order = DAYS[f.day];
    let count = order.iter().filter(|&&n| n > 0).count() as i32;
    let mut x = 319 - count * 17;
    for (i, &n) in order.iter().enumerate() {
        if n > 0 {
            a.put(c, a.icons[i], x, 13);
            txt!(
                x + 24,
                21,
                7.2,
                if f.stock[i] >= n { MINT } else { WHITE },
                format!("{}/{}", f.stock[i].min(n), n)
            );
            x += 34;
        }
    }
    panel(c, 398, 8, 26, 26);
    for x in [406, 413] {
        pill(
            c,
            x,
            15,
            3,
            12,
            1,
            if inside(m, 398, 8, 26, 26) {
                GOLD
            } else {
                WHITE
            },
        );
    }
    panel(c, 68, 202, 234, 30);
    for (i, name) in NAMES.iter().enumerate() {
        let x = 71 + i as i32 * 57;
        let active = i == f.seed;
        if active || inside(m, x, 205, 56, 24) {
            pill(c, x, 205, 56, 24, 5, if active { MINT } else { 0x254652 });
        }
        let k = if active { INK } else { WHITE };
        a.put(c, a.icons[i], x + 3, 209);
        txt!(x + 36, 214, 7.1, k, name);
        txt!(
            x + 36,
            222,
            5.6,
            if active { 0x276455 } else { DIM },
            format!("{} op zak", f.stock[i])
        );
    }
    panel(c, 308, 202, 56, 30);
    let shop = inside(m, 308, 202, 56, 30);
    txt!(336, 214, 7.2, if shop { WHITE } else { GOLD }, "Werkplaats");
    txt!(336, 222, 5.6, DIM, "[ B ]");
    if menu.settings.hints || f.notice > 0. {
        let hint = if f.notice > 0. {
            f.message.clone()
        } else if let Some(i) = field(m.0, m.1) {
            match f.plots[i] {
                None => format!("{} zaaien", NAMES[f.seed]),
                Some(p) if p.growth >= 1. => format!("{} oogsten", NAMES[p.kind]),
                Some(p) => format!("Water geven    {}%", (p.growth * 100.) as i32),
            }
        } else if !f.started {
            "Klik op een fonkelend gewas om te oogsten".into()
        } else if f.streak >= 2 && f.time - f.last < 2.5 {
            format!("Oogstreeks    ×{}", f.streak)
        } else if !f.queue.is_empty() {
            format!("{} in de rij    ·    Rechtsklik wist", f.queue.len())
        } else {
            "Sleep om te zaaien    ·    Klik voor water".into()
        };
        let w = (hint.chars().count() as i32 * 3 + 18).max(64);
        pill(c, 216 - w / 2, 182, w, 15, 7, INK);
        txt!(
            216,
            189,
            6.6,
            if f.notice > 0. { GOLD } else { WHITE },
            hint
        );
    }
    if f.mode != Mode::Play {
        list.clear();
        c.fill_rect(0., 0., 432., 240., Color::hex(0x062335).with_alpha(159));
        panel(c, 102, 38, 228, 164);
        let heading = match f.mode {
            Mode::Shop => "Werkplaats",
            _ => "Alle havens bereikt!",
        };
        txt!(216, 56, 12, WHITE, heading);
        if f.mode == Mode::Shop {
            txt!(216, 71, 7, GOLD, format!("{} goud beschikbaar", f.coins));
            for i in 0..3 {
                let y = 81 + i as i32 * 29;
                let ok = f.coins >= COST[i] && !f.perks[i];
                pill(
                    c,
                    116,
                    y,
                    200,
                    26,
                    5,
                    if ok && inside(m, 116, y, 200, 26) {
                        0x386062
                    } else {
                        0x203f4b
                    },
                );
                txt!(
                    184,
                    y + 9,
                    7.5,
                    WHITE,
                    ["Snelle laarzen", "Compost", "Druppelslang"][i]
                );
                txt!(
                    184,
                    y + 18,
                    6,
                    DIM,
                    [
                        "Loop ruim 70% sneller",
                        "Alle gewassen groeien 50% sneller",
                        "Geef direct water bij het zaaien"
                    ][i]
                );
                let label = if f.perks[i] {
                    "In bezit".into()
                } else {
                    format!("{} goud", COST[i])
                };
                txt!(283, y + 13, 7, if ok { GOLD } else { MINT }, label);
            }
        } else {
            txt!(216, 91, 8, MINT, "TOTALE OPBRENGST");
            txt!(216, 113, 18, GOLD, format!("{} goud", f.score));
            txt!(
                216,
                141,
                7,
                WHITE,
                "Zes schepen bevoorraad. Tijd voor een nieuw tij."
            );
        }
        pill(
            c,
            154,
            172,
            124,
            21,
            7,
            if inside(m, 154, 172, 124, 21) {
                WHITE
            } else {
                MINT
            },
        );
        txt!(
            216,
            182,
            8,
            INK,
            if f.mode == Mode::Finish {
                "Opnieuw spelen"
            } else {
                "Verder spelen"
            }
        );
    }
    list
}
