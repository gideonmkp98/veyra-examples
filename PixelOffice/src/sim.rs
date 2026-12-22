use serde::{Deserialize, Serialize};

pub const GENRES: [&str; 3] = ["ARCADE", "PUZZEL", "AVONTUUR"];
pub const THEMES: [&str; 3] = ["RUIMTE", "PIRATEN", "MAGIE"];
pub const CROWD: [&str; 3] = ["TIENERS", "FAMILIES", "FANS"];
pub const FEATURES: [&str; 4] = ["GEEN", "CO-OP", "EDITOR", "GAMEPAD"];
pub const SYSTEM: [&str; 2] = ["PC", "NOVA 16"];
pub const PRICE: [i32; 3] = [5, 12, 20];
pub const CHANNEL: [&str; 3] = ["POSTORDER", "BUURTCLUB", "WINKEL"];
pub const TASKS: [&str; 5] = ["CODE", "LEVELS", "BEELD + AUDIO", "TESTEN", "PROMOTIE"];
pub const MECH: [&str; 6] = [
    "ONTWIJKEN",
    "COMBOS",
    "BLOKKEN",
    "PATRONEN",
    "DIALOGEN",
    "SCHATTEN",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct Build {
    pub title: String,
    pub genre: usize,
    pub theme: usize,
    pub crowd: usize,
    pub feature: usize,
    pub system: usize,
    pub mech: usize,
    pub work: [i32; 5],
    pub tested: [bool; 3],
    pub demo: bool,
    pub port: bool,
    #[serde(default)]
    pub played: bool,
    pub cut: bool,
    pub id: usize,
}
impl Default for Build {
    fn default() -> Self {
        Self {
            title: "STAR DASH".into(),
            genre: 0,
            theme: 0,
            crowd: 0,
            feature: 1,
            system: 0,
            mech: 0,
            work: [0; 5],
            tested: [false; 3],
            demo: false,
            port: false,
            played: false,
            cut: false,
            id: 0,
        }
    }
}
impl Build {
    pub fn goal(&self) -> [i32; 5] {
        let g = self.genre;
        let mut need = [
            3 + (g == 0) as i32 + self.mech as i32,
            2 + g as i32,
            2 + (g == 2) as i32,
            2 + (g == 1) as i32,
            3,
        ];
        if self.port {
            need = [3, 1, 1, 2, 2]
        }
        need[0] += [0, 2, 3, 1][self.feature] + self.system as i32;
        need[3] += (self.feature != 0) as i32 + self.system as i32;
        need
    }
    pub fn ready(&self) -> bool {
        self.goal()
            .iter()
            .zip(self.work)
            .take(3)
            .all(|(&g, w)| w >= g)
            && (self.system == 0 || self.work[3] >= self.goal()[3])
    }
    pub fn score(&self) -> i32 {
        let goal = self.goal();
        let polish = (0..3)
            .map(|i| (self.work[i] - goal[i]).clamp(0, 2))
            .sum::<i32>();
        let fit = matches!((self.system, self.feature), (1, 1 | 3) | (0, 2));
        let audience = self.crowd == self.genre || (self.crowd == 1 && self.feature == 1);
        (57 + polish * 2
            + 4 * self.tested.iter().filter(|b| **b).count() as i32
            + 8 * fit as i32
            + 6 * audience as i32
            + 4 * (self.feature != 0) as i32
            - 9 * (goal[3] - self.work[3]).max(0)
            - 5 * self.cut as i32)
            .clamp(10, 100)
    }
    pub fn feedback(&self) -> &'static str {
        if self.work[0] < 2 {
            return "SCHRIJF EERST 2 PUNTEN CODE.";
        }
        if self.work[3] < self.goal()[3] {
            return match self.feature {
                1 => "SPELER TWEE LOOPT VAST. PLAN TESTS.",
                2 => "DE EDITOR WIST LEVELS. PLAN TESTS.",
                3 => "DE KNOPPEN HAPEREN. PLAN TESTS.",
                _ => [
                    "SPRONGEN HAPEREN. PLAN TESTS.",
                    "LEVEL 3 HEEFT GEEN UITWEG. TEST MEER.",
                    "TEKST VALT BUITEN BEELD. TEST MEER.",
                ][self.genre],
            };
        }
        if self.cut {
            return "WE MISSEN DE GESCHRAPTE EXTRA.";
        }
        if self.ready() {
            "DE BUILD IS STABIEL. KLAAR VOOR RELEASE!"
        } else {
            "STABIEL! WERK DE REST VAN DE BUILD AF."
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Release {
    pub build: Build,
    pub week: i32,
    pub price: i32,
    pub channel: usize,
    pub score: i32,
    pub sold: i32,
    pub patched: bool,
    pub income: i32,
}
#[derive(Serialize, Deserialize)]
pub struct Studio {
    pub week: i32,
    pub cash: i32,
    pub fans: i32,
    pub kit: bool,
    pub ram: bool,
    pub monitor: bool,
    pub club: bool,
    pub current: Option<Build>,
    pub archive: Vec<Release>,
    pub mail: Vec<String>,
    pub costs: i32,
    pub fees: i32,
    pub deadline: Option<i32>,
}
impl Default for Studio {
    fn default() -> Self {
        Self {
            week: 0,
            cash: 450,
            fans: 0,
            kit: false,
            ram: false,
            monitor: false,
            club: false,
            current: None,
            archive: vec![],
            mail: vec![
                "MILA / KOM MET JE PROTOTYPE NAAR DE WOONKAMER. IK HEB EEN TWEEDE CONTROLLER!"
                    .into(),
            ],
            costs: 0,
            fees: 0,
            deadline: None,
        }
    }
}
impl Studio {
    pub fn trend(&self) -> usize {
        (self.week / 6) as usize % 3
    }
    pub fn note(&mut self, s: impl Into<String>) {
        self.mail.insert(0, s.into());
        self.mail.truncate(30)
    }
    fn pay(&mut self, n: i32) {
        self.cash -= n;
        self.costs += n
    }
    fn advance(&mut self) {
        self.week += 1;
        self.pay(25);
        for r in &mut self.archive {
            let age = self.week - r.week;
            if age <= 8 {
                let units = (r.score / 10 + r.build.work[4].min(6) - age).max(0);
                let income = units * r.price;
                r.sold += units;
                r.income += income;
                self.cash += income;
            }
        }
        if self.deadline.is_some_and(|d| self.week > d) {
            self.deadline = None;
            self.note("NOVA / DE PROMOTIE IS VOORBIJ. JE KUNT NOG STEEDS ZELF UITGEVEN.")
        }
    }
    pub fn start(&mut self, mut b: Build) {
        if self.current.is_some() || b.system == 1 && !self.kit {
            return;
        }
        if !b.port {
            b.id = self.archive.len()
        }
        self.current = Some(b)
    }
    pub fn plan(&mut self, plan: [i32; 5]) {
        let Some(b) = &mut self.current else { return };
        for (i, n) in plan.into_iter().enumerate() {
            b.work[i] += n
        }
        if self.ram && plan[3] > 0 {
            b.work[3] += 1
        }
        if self.monitor && plan[2] > 0 {
            b.work[2] += 1
        }
        self.advance()
    }
    pub fn visit(&mut self, place: usize) {
        let Some(b) = &mut self.current else { return };
        if b.work[0] < 2 || b.tested[place] {
            return;
        }
        b.tested[place] = true;
        b.work[3] += 1;
        let response = match place {
            0 if b.feature == 1 => "MILA / CO-OP IS HET BESTE DEEL!",
            0 => "MILA / IK WIL OOK MEESPELEN!",
            1 => "WINKEL / GETEST OP EEN TRAGE PC.",
            _ => {
                self.club = true;
                b.work[4] += 2;
                "CLUB / TWEE SPELERS. WE VERKOPEN JE GAME!"
            }
        };
        let msg = format!("{} {}", response, b.feedback());
        self.advance();
        self.note(msg)
    }
    pub fn job(&mut self) {
        self.cash += 160;
        self.fees += 160;
        self.advance();
        self.note("WINKEL / BEDANKT VOOR DE REPARATIE! +$160.")
    }
    pub fn buy(&mut self, i: usize) {
        let cost = [250, 125, 175][i];
        let item = match i {
            0 => &mut self.kit,
            1 => &mut self.ram,
            _ => &mut self.monitor,
        };
        if *item || self.cash < cost {
            return;
        }
        *item = true;
        self.pay(cost)
    }
    pub fn demo(&mut self) {
        if let Some(b) = &mut self.current
            && b.work[0] >= 2
            && !b.demo
        {
            b.demo = true;
            b.work[4] += 2;
            self.fans += 8;
            self.advance();
            self.note("DEMO / 8 NIEUWE FANS VIA DISKETTE. DE BETAALDE VERSIE KAN LATER.")
        }
    }
    pub fn publish(&mut self, price: i32, channel: usize) {
        if !self.current.as_ref().is_some_and(Build::ready) || channel == 1 && !self.club {
            return;
        }
        let b = self.current.take().unwrap();
        let score = b.score();
        let bonus = b.system == 1 && b.feature == 1 && self.deadline.is_some();
        let demand = score - 24
            + self.fans.min(150) / 3
            + b.work[4].min(8) * 6
            + 20 * (b.theme == self.trend()) as i32
            + [0, 15, 28][channel]
            + 30 * bonus as i32;
        let sold = (demand * (135 - price * 3 - (price - 12).max(0) * (85 - score).max(0) / 4)
            / 100)
            .max(1);
        let income = sold * price;
        if channel == 2 {
            self.pay(150)
        }
        self.fans += sold / 5;
        self.cash += income;
        if bonus {
            self.deadline = None;
            self.note(
                "NOVA / OP TIJD! ONZE CAMPAGNE BEREIKTE 30 EXTRA KOPERS VOOR DE PRIJSCORRECTIE.",
            )
        }
        if self.archive.is_empty() && b.system == 0 {
            self.deadline = Some(self.week + 8);
            self.note("NOVA / RELEASE CO-OP OP NOVA 16 BINNEN 8 WEKEN VOOR EXTRA PUBLICITEIT.")
        }
        self.note(format!(
            "{} / {} VAN 100. {}",
            b.title,
            score,
            if score < 55 {
                "DE BUGS ZITTEN IN DE WEG."
            } else if score < 75 {
                "LEUK IDEE. IETS MEER POLIJSTEN!"
            } else {
                "DEZE BLIJFT IN DE DRIVE!"
            }
        ));
        self.archive.push(Release {
            build: b,
            week: self.week,
            score,
            price,
            channel,
            sold,
            patched: false,
            income,
        });
    }
    pub fn patch(&mut self, i: usize) {
        let r = &mut self.archive[i];
        if r.patched {
            return;
        }
        r.patched = true;
        r.score = (r.score + 10).min(100);
        self.fans += 5;
        self.advance();
        self.note("PATCH 1.1 / BUGS OPGELOST. +5 FANS.")
    }
    pub fn port(&mut self, i: usize) {
        let mut b = self.archive[i].build.clone();
        b.system = 1 - b.system;
        if self
            .archive
            .iter()
            .any(|r| r.build.id == b.id && r.build.system == b.system)
        {
            return;
        }
        b.port = true;
        b.played = false;
        b.work = [0; 5];
        b.tested = [false; 3];
        b.demo = false;
        self.start(b)
    }
}
