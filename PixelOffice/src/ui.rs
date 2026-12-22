use super::*;
use veyra::{AssetStore, Color, Region, Sprite, Vec2};
const BG: u32 = 0x17142c;
const INK: u32 = 0x100e23;
const PANEL: u32 = 0x272441;
const TILE: u32 = 0x393455;
const LILAC: u32 = 0xbcb2dc;
const WHITE: u32 = 0xfff3da;
const MINT: u32 = 0x65efcb;
const GOLD: u32 = 0xffc06c;
const PINK: u32 = 0xff7985;
const ROOM: [&str; 4] = ["SLAAPKAMER", "WOONKAMER", "PC WINKEL", "BUURTCLUB"];
type Area = (i32, i32, i32, i32);
pub struct Ui {
    pub c: Canvas,
    store: AssetStore,
    rooms: [Sprite; 3],
    icons: [Sprite; 4],
    buttons: Vec<(Area, Action)>,
    pub mouse: Option<(i32, i32)>,
}
impl Ui {
    pub fn new() -> Self {
        let mut store = AssetStore::default();
        let rooms = [
            ("home", include_bytes!("../assets/home.png").as_slice()),
            ("shop", include_bytes!("../assets/shop.png").as_slice()),
            ("club", include_bytes!("../assets/club.png").as_slice()),
        ]
        .map(|(key, data)| {
            let id = store.load_png_bytes(key, data).unwrap();
            store.full_sprite(id, (0, 0)).unwrap()
        });
        let sheet = store
            .load_png_bytes("icons", include_bytes!("../assets/sprites.png"))
            .unwrap();
        let icons = std::array::from_fn(|i| {
            store
                .sprite(
                    sheet,
                    Region::new(i % 2 * 64, [0, 0, 64, 59][i], 64, [64, 57, 64, 66][i]),
                    (0, 0),
                )
                .unwrap()
        });
        Self {
            c: Canvas::new(W, H),
            store,
            rooms,
            icons,
            buttons: vec![],
            mouse: None,
        }
    }
    fn over(&self, (x, y, w, h): Area) -> bool {
        self.mouse
            .is_some_and(|(a, b)| a >= x && a < x + w && b >= y && b < y + h)
    }
    pub fn hit(&self) -> Option<Action> {
        self.buttons
            .iter()
            .rev()
            .find(|(area, _)| self.over(*area))
            .map(|(_, a)| *a)
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.c
            .fill_rect(x as f32, y as f32, w as f32, h as f32, Color::hex(color))
    }
    fn txt(&mut self, x: i32, y: i32, s: &str, color: u32) {
        font::text(&mut self.c, s, x as f32, y as f32, 1., Color::hex(color))
    }
    fn big(&mut self, x: i32, y: i32, s: &str, color: u32) {
        font::text(&mut self.c, s, x as f32, y as f32, 2., Color::hex(color))
    }
    fn wrap(&mut self, mut y: i32, s: &str) {
        let mut line = String::new();
        for word in s.split_whitespace() {
            if line.len() + word.len() > 42 {
                self.txt(292, y, &line, WHITE);
                line.clear();
                y += 13
            }
            line.push_str(word);
            line.push(' ')
        }
        self.txt(292, y, &line, WHITE)
    }
    fn button(&mut self, area: Area, s: &str, a: Action, color: u32, enabled: bool) {
        let (x, y, w, h) = area;
        let hover = self.over(area) && enabled;
        let bg = if hover {
            WHITE
        } else if !enabled {
            PANEL
        } else {
            color
        };
        self.rect(x, y + 2, w, h, INK);
        self.rect(x, y, w, h, bg);
        let fg = if !enabled {
            0x817999
        } else if bg == TILE {
            WHITE
        } else {
            INK
        };
        self.txt(x + (w - s.len() as i32 * 6 + 1) / 2, y + (h - 7) / 2, s, fg);
        if enabled {
            self.buttons.push((area, a))
        }
    }
    fn btn(&mut self, y: i32, s: &str, a: Action) {
        self.button((292, y, 262, 19), s, a, TILE, true)
    }
    fn primary(&mut self, s: &str, a: Action, on: bool) {
        self.button((292, 249, 262, 23), s, a, MINT, on)
    }
    fn icon(&mut self, i: usize, x: i32, y: i32) {
        self.c.draw_sprite(
            &self.store,
            self.icons[i],
            Vec2::new(x as f32, y as f32),
            false,
        )
    }
    fn heading(&mut self, title: &str) {
        self.big(292, 53, title, WHITE)
    }
    fn row(&mut self, y: i32, k: &str, v: &str) {
        self.txt(292, y, k, LILAC);
        self.txt(554 - v.len() as i32 * 6, y, v, WHITE)
    }
    fn pager(&mut self, i: usize, len: usize) {
        self.button((450, 49, 22, 18), "-", Prev, TILE, i > 0);
        self.txt(478, 55, &format!("{}/{}", i + 1, len), WHITE);
        self.button((535, 49, 19, 18), "+", Next, TILE, i + 1 < len);
    }
    fn lounge(&mut self, t: f32) {
        self.rect(10, 42, 256, 192, 0x85405b);
        for x in (11..265).step_by(12) {
            self.rect(x, 42, 2, 192, 0x743552)
        }
        self.rect(10, 162, 256, 72, 0x4c2848);
        for y in (166..234).step_by(9) {
            self.rect(10, y, 256, 2, 0x331e3b)
        }
        for x in [18, 192] {
            self.rect(x, 52, 66, 85, INK);
            self.rect(x + 4, 56, 58, 77, 0xf38161);
            self.rect(x + 4, 84, 58, 49, GOLD);
            for j in 0..7 {
                let h = (j * 19) % 24 + 8;
                self.rect(x + 4 + j * 8, 133 - h, 9, h, 0x67375c);
                self.rect(x + 6 + j * 8, 136 - h, 3, 5, GOLD)
            }
            self.rect(x + 31, 56, 4, 77, INK);
            self.rect(x, 90, 66, 4, INK);
        }
        self.rect(72, 137, 132, 39, INK);
        self.rect(75, 140, 126, 6, 0xc16450);
        self.rect(88, 74, 100, 64, INK);
        self.rect(91, 77, 94, 58, 0x665173);
        self.rect(95, 81, 75, 50, INK);
        self.rect(98, 84, 69, 44, 0x237691);
        self.rect(131, 84, 2, 44, MINT);
        self.rect(102, 95, 3, 14, WHITE);
        self.rect(160, 105, 3, 14, WHITE);
        self.rect(
            129 + (24. * (t * 3.).sin()) as i32,
            104 + (15. * (t * 4.).sin()) as i32,
            4,
            4,
            GOLD,
        );
        self.rect(174, 118, 6, 4, PINK);
        for x in [82, 150] {
            self.rect(x, 143, 41, 38, INK);
            self.rect(x + 5, 137, 31, 9, INK);
            self.rect(x + 4, 146, 33, 23, 0x472442);
            self.rect(x + 8, 141, 16, 5, 0x75334d);
            self.rect(x - 9, 173, 59, 25, INK);
            self.rect(x - 6, 177, 53, 20, if x == 82 { PINK } else { GOLD })
        }
        self.rect(35, 187, 207, 47, INK);
        self.rect(40, 191, 197, 43, 0x275069);
        self.rect(40, 191, 197, 5, 0x419999);
        for x in [48, 111, 174] {
            self.rect(x, 200, 58, 30, 0x286b78)
        }
        self.icon(1, 10, 162)
    }
}

impl Office {
    pub fn paint(&mut self) {
        let u = &mut self.ui;
        let s = &self.save.studio;
        u.buttons.clear();
        u.c.clear(Color::hex(BG));
        u.rect(0, 0, 576, 32, INK);
        u.big(10, 9, "PIXEL", WHITE);
        u.big(81, 9, "OFFICE", GOLD);
        u.txt(
            184,
            13,
            &format!("WEEK {:02} / {}", s.week % 52 + 1, 1995 + s.week / 52),
            LILAC,
        );
        u.txt(
            304,
            13,
            &format!("${}", s.cash),
            if s.cash < 0 { PINK } else { MINT },
        );
        u.txt(398, 13, &format!("{} FANS", s.fans), GOLD);
        u.txt(
            500,
            13,
            if self.save_error {
                "SAVE FOUT"
            } else {
                "BYTE OS 95"
            },
            if self.save_error { PINK } else { LILAC },
        );
        let place = if let Place(p) = self.page { p } else { 0 };
        u.rect(8, 40, 260, 196, INK);
        if place == 1 {
            u.lounge(self.elapsed)
        } else {
            u.c.draw_sprite(
                &u.store,
                u.rooms[[0, 0, 1, 2][place]],
                Vec2::new(10., 42.),
                false,
            );
            if place == 0 {
                if s.monitor {
                    u.rect(170, 116, 36, 37, INK);
                    u.rect(172, 118, 32, 33, 0x76dce2)
                }
                for j in 0..s.archive.len().min(7) as i32 {
                    u.rect(226 + j * 4, 80, 3, 11, [PINK, MINT, GOLD][j as usize % 3])
                }
                for i in 0..5 {
                    u.rect(
                        172,
                        122 + i * 5,
                        6 + ((self.elapsed * 6.) as i32 + 3 * i) % 18,
                        1,
                        0x287583,
                    )
                }
            }
        }
        u.rect(16, 48, 88, 16, INK);
        u.rect(21, 53, 5, 5, MINT);
        u.txt(31, 53, ROOM[place], WHITE);
        u.button(
            (10, 243, 122, 29),
            "BUURTKAART",
            Go(Map),
            if self.page == Map { GOLD } else { TILE },
            true,
        );
        u.button(
            (138, 243, 128, 29),
            if place == 0 {
                "NAAR WINKEL"
            } else {
                "NAAR HUIS"
            },
            if place == 0 { Go(Place(2)) } else { Home },
            TILE,
            true,
        );
        u.rect(280, 42, 286, 239, INK);
        u.rect(280, 40, 286, 239, PANEL);
        u.rect(280, 40, 286, 2, MINT);
        for (i, (name, p)) in [
            ("DEVSTUDIO", Dev),
            ("POSTVAK", Mail),
            ("MARKT", Market),
            ("BOEKHOUDING", Ledger),
            ("ARCHIEF", Archive),
        ]
        .into_iter()
        .enumerate()
        {
            u.button(
                (10 + i as i32 * 112, 295, 107, 21),
                name,
                Go(p),
                if self.page == p { MINT } else { TILE },
                true,
            )
        }
        if self.page == Dev && s.current.as_ref().is_some_and(|b| b.work[0] >= 2) {
            u.button(
                (113, 205, 145, 21),
                "SPEEL PROTOTYPE  >",
                Go(Play(false)),
                GOLD,
                true,
            );
        }
        if self.page == Archive && !s.archive.is_empty() {
            u.button(
                (113, 205, 145, 21),
                "SPEEL RELEASE  >",
                Go(Play(true)),
                GOLD,
                true,
            );
        }
        match self.page {
            Play(old) => {
                let b = if old {
                    &s.archive[self.index].build
                } else {
                    s.current.as_ref().unwrap()
                };
                u.play(b, &self.round, old)
            }
            Dev if s.current.is_none() => {
                let b = &self.save.draft;
                u.heading("NIEUWE GAME");
                u.txt(474, 58, "2D / IDEE", MINT);
                u.button(
                    (292, 76, 262, 20),
                    &format!("TITEL   {}{}", b.title, if self.editing { "!" } else { "" }),
                    Edit,
                    if self.editing { GOLD } else { TILE },
                    true,
                );
                for (i, (k, v)) in [
                    ("GENRE", GENRES[b.genre]),
                    ("THEMA", THEMES[b.theme]),
                    ("PUBLIEK", CROWD[b.crowd]),
                    ("SPELSYSTEEM", MECH[b.genre * 2 + b.mech]),
                    ("EXTRA", FEATURES[b.feature]),
                    ("PLATFORM", SYSTEM[b.system]),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 103 + i as i32 * 21;
                    u.txt(292, y + 5, k, LILAC);
                    u.button(
                        (398, y, 156, 18),
                        &format!("{}  >", v),
                        Select(i),
                        TILE,
                        true,
                    )
                }
                let ok = b.system == 0 || s.kit;
                u.txt(
                    292,
                    234,
                    &if ok {
                        format!(
                            "{} WERKPUNTEN / KLIK OM TE WIJZIGEN",
                            b.goal()[..4].iter().sum::<i32>()
                        )
                    } else {
                        "KOOP EERST EEN DEVKIT IN DE WINKEL.".into()
                    },
                    GOLD,
                );
                u.primary("START PROJECT  >", Start, ok)
            }
            Dev => {
                let b = s.current.as_ref().unwrap();
                u.heading(&b.title);
                u.txt(
                    292,
                    73,
                    &format!(
                        "{} / {} / {} / {}",
                        SYSTEM[b.system],
                        GENRES[b.genre],
                        FEATURES[b.feature],
                        if b.port { "PORT" } else { "BUILD" }
                    ),
                    MINT,
                );
                let free = 5 - self.plan.iter().sum::<i32>();
                u.txt(292, 90, "WEEKPLAN", GOLD);
                u.txt(384, 90, "GEDAAN", LILAC);
                u.txt(470, 90, &format!("VRIJ  {} / 5", free), GOLD);
                for (i, goal) in b.goal().into_iter().enumerate() {
                    let y = 102 + i as i32 * 19;
                    u.txt(292, y + 5, TASKS[i], WHITE);
                    u.rect(383, y + 6, 44, 4, INK);
                    u.rect(
                        383,
                        y + 6,
                        44 * b.work[i].min(goal) / goal,
                        4,
                        if i == 4 { GOLD } else { MINT },
                    );
                    u.txt(433, y + 5, &format!("{}/{}", b.work[i], goal), LILAC);
                    u.button((478, y, 22, 15), "-", Point(i, -1), TILE, self.plan[i] > 0);
                    u.txt(511, y + 4, &self.plan[i].to_string(), WHITE);
                    u.button((530, y, 24, 15), "+", Point(i, 1), TILE, free > 0)
                }
                u.txt(292, 202, b.feedback(), GOLD);
                u.button(
                    (292, 218, 82, 19),
                    "DEMO -1W",
                    Demo,
                    TILE,
                    b.work[0] >= 2 && !b.demo,
                );
                u.button((380, 218, 90, 19), "EXTRA WEG", Cut, TILE, b.feature > 0);
                u.button((476, 218, 78, 19), "RELEASE", Go(Launch), GOLD, b.ready());
                u.primary("WERK 1 WEEK  /  -$25", Work, free < 5)
            }
            Map => {
                u.heading("DE BUURT");
                for (i, name) in ROOM.iter().enumerate() {
                    let x = 292 + (i % 2) as i32 * 134;
                    let y = 79 + (i / 2) as i32 * 98;
                    let area = (x, y, 128, 90);
                    u.rect(x, y, 128, 90, if u.over(area) { 0x544972 } else { TILE });
                    u.icon([0, 1, 2, 3][i], x + 32, y + 2);
                    u.txt(x + 64 - name.len() as i32 * 3, y + 72, name, WHITE);
                    u.buttons
                        .push((area, if i == 0 { Home } else { Go(Place(i)) }))
                }
            }
            Place(p) => {
                u.heading(ROOM[p]);
                u.wrap(80,["","MILA / IK HEB EEN TWEEDE CONTROLLER. ZULLEN WE SAMEN DE BUILD TESTEN?","JOOP / IK KAN JE BUILD OP EEN OUDE PC TESTEN. OF WIL JE WAT BIJVERDIENEN?","NOOR / LAAT JE GAME ZIEN! JE KRIJGT 2 PROMOTIEPUNTEN EN MAG HIER VERKOPEN."][p]);
                if p == 2 {
                    for (i, label) in [
                        "NOVA DEVKIT  /  $250",
                        "RAM  /  +1 BIJ TESTEN  /  $125",
                        "MONITOR  /  +1 BIJ BEELD  /  $175",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let owned = [s.kit, s.ram, s.monitor][i];
                        u.button(
                            (292, 115 + 24 * i as i32, 262, 19),
                            if owned {
                                ["DEVKIT IN BEZIT", "RAM IN BEZIT", "MONITOR IN BEZIT"][i]
                            } else {
                                label
                            },
                            Buy(i),
                            TILE,
                            !owned && s.cash >= [250, 125, 175][i],
                        )
                    }
                    u.btn(190, "REPAREER PC  /  +$160  /  1 WEEK", Job)
                } else {
                    u.icon(if p == 1 { 1 } else { 3 }, 390, 131)
                }
                let tested = s.current.as_ref().is_some_and(|b| b.tested[p - 1]);
                let ok = s.current.as_ref().is_some_and(|b| b.work[0] >= 2);
                u.txt(
                    292,
                    228,
                    if tested {
                        "DEZE BUILD IS HIER AL GETEST."
                    } else if ok {
                        "INCLUSIEF 1 TESTPUNT."
                    } else {
                        "MAAK EERST EEN PROTOTYPE MET 2 CODE."
                    },
                    GOLD,
                );
                u.primary("TEST BUILD  /  1 WEEK", Test(p - 1), ok && !tested)
            }
            Launch => {
                u.heading("RELEASE");
                u.row(82, "PROJECT", &s.current.as_ref().unwrap().title);
                u.row(
                    100,
                    "VANDAAG",
                    &format!("WEEK {} / {}", s.week % 52 + 1, 1995 + s.week / 52),
                );
                u.btn(119, &format!("PRIJS   $ {}  >", PRICE[self.price]), Price);
                u.btn(
                    144,
                    &format!("KANAAL   {}  >", CHANNEL[self.channel]),
                    Channel,
                );
                let ok = match self.channel {
                    1 => s.club,
                    2 => s.cash >= 150,
                    _ => true,
                };
                u.wrap(
                    177,
                    match self.channel {
                        0 => "GEEN KOSTEN. VERSTUUR ZELF PER POST.",
                        1 if !ok => "TEST EERST EEN BUILD IN DE BUURTCLUB.",
                        1 => "LOKALE VERKOOP. +15 BEREIK.",
                        _ => "LANDELIJK BEREIK +28. KOST $150 VOORAF.",
                    },
                );
                u.btn(217, "UITSTELLEN / VERDER WERKEN", Home);
                u.primary("NU UITBRENGEN  >", Publish, ok)
            }
            Market => {
                u.heading("MARKT");
                u.row(86, "POPULAIR THEMA", THEMES[s.trend()]);
                u.row(
                    105,
                    "TRENDWISSEL OVER",
                    &format!("{} WEKEN", 6 - s.week % 6),
                );
                u.wrap(130,"ARCADE TREKT TIENERS. FAMILIES HOUDEN VAN PUZZELS EN CO-OP. TROUWE FANS ZOEKEN AVONTUUR.");
                u.wrap(177,"PC SPELERS WILLEN EEN EDITOR. OP NOVA 16 SCOREN CO-OP EN GAMEPAD GOED. EEN HOGE PRIJS REMT DE VERKOOP BIJ MATIGE REVIEWS.");
                u.primary("NAAR DEVSTUDIO", Home, true)
            }
            Ledger => {
                u.heading("BOEKHOUDING");
                for (i, (key, value)) in [
                    ("STARTKAPITAAL", 450),
                    ("REPARATIES", s.fees),
                    ("GAMEVERKOOP", s.archive.iter().map(|r| r.income).sum()),
                    ("UITGAVEN", -s.costs),
                    ("SALDO", s.cash),
                ]
                .iter()
                .enumerate()
                {
                    u.row(87 + i as i32 * 21, key, &format!("$ {value}"))
                }
                u.wrap(
                    202,
                    "VASTE LASTEN $25 PER WEEK. EEN KLUS IN DE WINKEL LEVERT NETTO $135 OP.",
                );
                u.primary("BEZOEK WINKEL", Go(Place(2)), true)
            }
            Mail => {
                u.heading("POSTVAK");
                u.pager(self.index, s.mail.len());
                u.wrap(94, &s.mail[self.index]);
                if let Some(d) = s.deadline {
                    u.txt(
                        292,
                        185,
                        &format!("NOVA DEAL / NOG {} WEKEN", d - s.week),
                        GOLD,
                    )
                }
                u.btn(214, "NAAR DE BUURT", Go(Map));
                u.primary("VERDER WERKEN", Home, true)
            }
            Archive if s.archive.is_empty() => {
                u.heading("ARCHIEF");
                u.icon(2, 390, 103);
                u.wrap(
                    188,
                    "HIER KOMEN JE UITGEBRACHTE GAMES EN HUN VERKOOPCIJFERS.",
                );
                u.primary("NAAR DEVSTUDIO", Home, true)
            }
            Archive => {
                let r = &s.archive[self.index];
                let b = &r.build;
                u.heading("ARCHIEF");
                u.pager(self.index, s.archive.len());
                u.big(292, 81, &b.title, GOLD);
                u.txt(
                    292,
                    104,
                    &format!(
                        "{} / {} / {} / {}",
                        SYSTEM[b.system], GENRES[b.genre], THEMES[b.theme], FEATURES[b.feature]
                    ),
                    MINT,
                );
                u.row(
                    121,
                    &format!("WEEK {} / {}", r.week % 52 + 1, 1995 + r.week / 52),
                    &format!("{}  $ {}", CHANNEL[r.channel], r.price),
                );
                u.row(138, "REVIEW BIJ RELEASE", &format!("{} / 100", b.score()));
                u.row(155, "VERKOCHT", &format!("{} STUKS", r.sold));
                u.row(172, "OMZET", &format!("$ {}", r.income));
                u.row(189, "HUIDIGE SCORE", &format!("{} / 100", r.score));
                let done = s
                    .archive
                    .iter()
                    .any(|a| a.build.id == b.id && a.build.system != b.system);
                let kit = b.system == 0 && !s.kit;
                u.button(
                    (292, 214, 119, 20),
                    if r.patched {
                        "PATCH 1.1"
                    } else {
                        "PATCH  /  1 WEEK"
                    },
                    Patch,
                    TILE,
                    !r.patched,
                );
                u.button(
                    (417, 214, 137, 20),
                    if done {
                        "GEPORT"
                    } else if kit {
                        "KOOP DEVKIT"
                    } else if b.system == 0 {
                        "PORT NOVA 16"
                    } else {
                        "PORT PC"
                    },
                    if kit { Go(Place(2)) } else { Port },
                    GOLD,
                    !done && s.current.is_none(),
                );
                u.primary(
                    if s.current.is_none() {
                        "NIEUWE GAME  >"
                    } else {
                        "TERUG NAAR BUILD"
                    },
                    Home,
                    true,
                )
            }
        }
    }
}
#[cfg(test)]
impl Office {
    pub fn ui_for_test(&self, b: Action) -> (i32, i32) {
        let ((x, y, w, h), _) = self
            .ui
            .buttons
            .iter()
            .find(|(_, a)| *a == b)
            .unwrap_or_else(|| panic!("Missing {b:?}"));
        (x + w / 2, y + h / 2)
    }
}

impl Ui {
    fn play(&mut self, b: &Build, r: &Round, old: bool) {
        let tint = [MINT, GOLD, PINK][b.theme];
        self.heading(&b.title);
        self.txt(
            292,
            76,
            &format!("{} / {}", GENRES[b.genre], THEMES[b.theme]),
            tint,
        );
        self.rect(292, 91, 262, 150, INK);
        if r.won {
            self.big(325, 142, "LEVEL GEHAALD", tint);
            self.txt(
                315,
                174,
                if old {
                    "JE SPEELT DE ORIGINELE VERSIE."
                } else {
                    "EIGEN TEST KLAAR. BONUS EENMALIG."
                },
                WHITE,
            );
            self.btn(215, "OPNIEUW", Go(Play(old)))
        } else {
            match b.genre {
                0 => {
                    self.txt(
                        301,
                        101,
                        &format!("VANG 8 STERREN MET DE MUIS   {}/8", r.step),
                        WHITE,
                    );
                    for i in 0..27 {
                        self.rect(299 + i * 57 % 244, 120 + i * 43 % 111, 1, 1, LILAC)
                    }
                    let t = r.time * 2. + r.step as f32 * 2.7;
                    let x = 411 + (t.sin() * 103.) as i32;
                    let y = 162 + ((t * 1.63).cos() * 43.) as i32;
                    let area = (x, y, 25, 25);
                    self.buttons.push((area, Tap(0)));
                    for j in 0..10 {
                        let w = 10 / (j + 1);
                        self.rect(x + 12 - w, y + 12 - j, w * 2 + 1, 1, tint);
                        self.rect(x + 12 - w, y + 12 + j, w * 2 + 1, 1, tint)
                    }
                    self.rect(x + 10, y + 10, 5, 5, WHITE)
                }
                1 => {
                    self.txt(303, 101, "DOOF ALLE LICHTEN. ELKE KLIK DRAAIT", WHITE);
                    self.txt(303, 113, "OOK DE DIRECTE BUREN OM.", WHITE);
                    for i in 0..9 {
                        self.button(
                            (373 + (i % 3) as i32 * 34, 132 + (i / 3) as i32 * 34, 30, 30),
                            "",
                            Tap(i),
                            if r.lights & (1 << i) > 0 { tint } else { TILE },
                            true,
                        )
                    }
                }
                _ => {
                    let (story, a, b) = match r.step {
                        0 => (
                            "JE STAAT VOOR EEN GESLOTEN POORT. ER GLINSTERT IETS IN HET GRAS.",
                            "DUW DE POORT OPEN",
                            "ZOEK IN HET GRAS",
                        ),
                        1 => (
                            "EEN SLEUTEL! OP HET LABEL STAAT DAT HET SLOT LINKS EEN VAL IS.",
                            "OPEN HET RECHTERSLOT",
                            "OPEN HET LINKERSLOT",
                        ),
                        _ => (
                            "ACHTER DE POORT LIGT DE SCHAT. DE WACHTER SLAAPT. LAAT HEM NIET SCHRIKKEN.",
                            "ROEP NAAR DE WACHTER",
                            "SLUIP LANGS HEM",
                        ),
                    };
                    self.wrap(107, story);
                    self.btn(174, a, Tap(0));
                    self.btn(203, b, Tap(1))
                }
            }
        }
        self.primary("TERUG", if old { Go(Archive) } else { Home }, true)
    }
}
