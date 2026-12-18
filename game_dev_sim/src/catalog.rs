pub const GOAL: i32 = 8000;
pub const RELEASE_LIMIT: usize = 3;
pub const MIN_WEEKS: i32 = 3;
pub const MAX_WEEKS: i32 = 7;
pub const SALE_PRICE: i32 = 8;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GameSpec {
    pub title: &'static str,
    pub genre: &'static str,
    pub cover: usize,
    pub code: i32,
    pub graphics: i32,
    pub base_sales: i32,
}

pub const GAMES: [GameSpec; 3] = [
    GameSpec {
        title: "NEON RUSH",
        genre: "ARCADE",
        cover: 0,
        code: 3,
        graphics: 2,
        base_sales: 330,
    },
    GameSpec {
        title: "BLOCK LAB",
        genre: "PUZZEL",
        cover: 1,
        code: 3,
        graphics: 1,
        base_sales: 300,
    },
    GameSpec {
        title: "MOON BAY",
        genre: "AVONTUUR",
        cover: 2,
        code: 2,
        graphics: 4,
        base_sales: 385,
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Task {
    Code,
    Graphics,
    Promotion,
}

impl Task {
    pub const ALL: [Self; 3] = [Self::Code, Self::Graphics, Self::Promotion];
    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "CODE",
            Self::Graphics => "GRAPHICS",
            Self::Promotion => "PROMOTIE",
        }
    }
    pub const fn cost(self) -> i32 {
        match self {
            Self::Code | Self::Graphics => 180,
            Self::Promotion => 300,
        }
    }
    pub fn target(self, game: GameSpec) -> i32 {
        match self {
            Self::Code => game.code,
            Self::Graphics => game.graphics,
            Self::Promotion => 2,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Upgrade {
    TurboPc,
    Modem,
    Prism,
    Aero,
}

impl Upgrade {
    pub const ALL: [Self; 4] = [Self::TurboPc, Self::Modem, Self::Prism, Self::Aero];
    pub fn price(self) -> i32 {
        match self {
            Self::TurboPc => 400,
            Self::Modem => 650,
            Self::Prism => 500,
            Self::Aero => 350,
        }
    }
    pub fn listing(self) -> (&'static str, &'static str) {
        match self {
            Self::TurboPc => ("TURBO PC", "9 SECONDEN PER WEEK OP 1X"),
            Self::Modem => ("MODEM", "50 EXTRA VERKOPEN PER GAME"),
            Self::Prism => ("PRISM 24", "BREEDBEELD / GRAPHICS 2X ZO SNEL"),
            Self::Aero => ("AERO ONE", "BUREAUSTOEL / CODE 25% SNELLER"),
        }
    }
}
