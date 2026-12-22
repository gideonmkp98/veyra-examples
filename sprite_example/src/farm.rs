use crate::game::Controls;
use crate::world::TILE;
use veyra::{Circle, Grid, Rect, TriggerZone, Vec2, nearest_interactable};
mod storage;
pub(crate) use storage::FarmSave;
mod view;

pub const COL: usize = 17;
pub const ROW: usize = 29;
pub const WIDTH: usize = 7;
pub const HEIGHT: usize = 3;
pub const SHOP: Vec2 = Vec2::new(560., 376.);
pub fn counter() -> Rect {
    Rect::new(SHOP.x - 26., SHOP.y - 21., 52., 21.)
}

struct Crop {
    name: &'static str,
    cost: u32,
    value: u32,
    seconds: f32,
}
const CROPS: [Crop; 3] = [
    Crop {
        name: "CARROT",
        cost: 2,
        value: 5,
        seconds: 12.,
    },
    Crop {
        name: "CAULIFLOWER",
        cost: 4,
        value: 10,
        seconds: 22.,
    },
    Crop {
        name: "GRAPES",
        cost: 7,
        value: 18,
        seconds: 35.,
    },
];
const FISH_PRICE: u32 = 6;
const GEM_PRICE: u32 = 12;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Plant {
    kind: usize,
    watered: bool,
    age: f32,
}
impl Plant {
    fn ready(self) -> bool {
        self.age >= CROPS[self.kind].seconds
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Panel {
    Inventory,
    Shop,
}

pub(crate) struct Farm {
    coins: u32,
    seeds: [u32; 3],
    produce: [u32; 3],
    pub fish: u32,
    pub crystals: u32,
    plots: Grid<Option<Plant>>,
    zones: Vec<TriggerZone<usize>>,
    selected: usize,
    panel: Option<Panel>,
    row: usize,
    feedback: &'static str,
}
impl Farm {
    pub fn new() -> Self {
        let plots = Grid::new(WIDTH, HEIGHT, TILE as f32, None)
            .with_origin(Vec2::new((COL * TILE) as f32, (ROW * TILE) as f32));
        let zones = plots
            .iter_cells()
            .enumerate()
            .map(|(i, (x, y, _))| {
                TriggerZone::new(i, Rect::centered(plots.cell_center(x, y), Vec2::splat(1.)))
            })
            .collect();
        Self {
            coins: 12,
            seeds: [3, 2, 1],
            produce: [0; 3],
            fish: 0,
            crystals: 0,
            plots,
            zones,
            selected: 0,
            panel: None,
            row: 0,
            feedback: "",
        }
    }
    pub fn open(&self) -> bool {
        self.panel.is_some()
    }
    pub fn inventory(&mut self) {
        self.row = self.selected;
        self.feedback = "";
        self.panel = Some(Panel::Inventory);
    }
    pub fn select(&mut self, i: usize) {
        if i < CROPS.len() {
            self.selected = i;
        }
    }
    pub fn panel_input(&mut self, c: &Controls) {
        if c.menu || c.inventory {
            self.panel = None;
            return;
        }
        let shop = self.panel == Some(Panel::Shop);
        if c.select != 0 {
            self.feedback = "";
        }
        self.row = (self.row as i32 + c.select).rem_euclid(8) as usize;
        if !shop && let Some(i) = c.seed {
            self.select(i);
            self.panel = None;
            return;
        }
        if !c.confirm && !c.interact {
            return;
        }
        if shop {
            self.feedback = self.trade(self.row);
        } else if self.row < CROPS.len() {
            self.selected = self.row;
            self.panel = None;
        }
    }
    fn trade(&mut self, row: usize) -> &'static str {
        if row < 3 {
            let cost = CROPS[row].cost;
            if self.coins < cost {
                return "NOT ENOUGH GOLD";
            }
            self.coins -= cost;
            self.seeds[row] += 1;
            self.selected = row;
            return "SEEDS BOUGHT AND EQUIPPED";
        }
        let (stock, price) = match row {
            3..=5 => (&mut self.produce[row - 3], CROPS[row - 3].value),
            6 => (&mut self.fish, FISH_PRICE),
            7 => (&mut self.crystals, GEM_PRICE),
            _ => return "",
        };
        if *stock == 0 {
            return "NONE IN YOUR BAG";
        }
        *stock -= 1;
        self.coins += price;
        "SOLD"
    }
    pub fn grow(&mut self, dt: f32) {
        for plant in self.plots.cells_mut().iter_mut().flatten() {
            if plant.watered {
                plant.age = (plant.age + dt).min(CROPS[plant.kind].seconds);
            }
        }
    }
    fn position(&self, i: usize) -> Vec2 {
        self.zones[i].bounds.center()
    }
    fn target(&self, pos: Vec2) -> Option<usize> {
        nearest_interactable(pos, 14.5, None, &self.zones)
    }
    fn at_shop(pos: Vec2) -> bool {
        Circle::new(SHOP, 33.).contains(pos) && pos.y >= SHOP.y - 4.
    }
    pub fn hint(&self, pos: Vec2) -> Option<&'static str> {
        if Self::at_shop(pos) {
            return Some("E / OPEN VILLAGE SHOP");
        }
        let plot = self.target(pos)?;
        Some(match self.plots.cells()[plot] {
            None if self.seeds[self.selected] == 0 => "NO SEEDS / 1 2 3 SWITCH OR VISIT SHOP",
            None => "E / PLANT    1 2 3 / SELECT SEEDS",
            Some(p) if p.ready() => "E / HARVEST",
            Some(p) if !p.watered => "E / WATER",
            _ => "GROWING",
        })
    }
    pub fn interact(&mut self, pos: Vec2) -> Option<&'static str> {
        if Self::at_shop(pos) {
            self.panel = Some(Panel::Shop);
            self.row = self.selected;
            self.feedback = "";
            return Some("");
        }
        let i = self.target(pos)?;
        Some(match &mut self.plots.cells_mut()[i] {
            None if self.seeds[self.selected] == 0 => "BUY SEEDS AT THE SHOP",
            slot @ None => {
                self.seeds[self.selected] -= 1;
                *slot = Some(Plant {
                    kind: self.selected,
                    watered: false,
                    age: 0.,
                });
                "PLANTED / E TO WATER"
            }
            Some(p) if p.ready() => {
                self.produce[p.kind] += 1;
                self.plots.cells_mut()[i] = None;
                "HARVESTED / ADDED TO BAG"
            }
            Some(p) if !p.watered => {
                p.watered = true;
                "WATERED"
            }
            _ => "STILL GROWING",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interaction_picks_the_closest_plot_and_respects_reach() {
        let f = Farm::new();
        let first = f.plots.cell_center(0, 0);
        assert_eq!(f.target(first + Vec2::new(7., 0.)), Some(0));
        assert_eq!(f.target(first + Vec2::new(9., 0.)), Some(1));
        assert_eq!(f.target(first - Vec2::new(16., 0.)), None);
    }
    #[test]
    fn every_crop_needs_water_and_can_be_sold_and_replanted() {
        for (i, crop) in CROPS.iter().enumerate() {
            let mut farm = Farm::new();
            let at = farm.position(i);
            let stock = farm.seeds[i];
            farm.select(i);
            farm.interact(at);
            assert_eq!(farm.seeds[i], stock - 1);
            farm.grow(60.);
            assert_eq!(farm.plots.cells()[i].unwrap().age, 0.);
            farm.interact(at);
            farm.grow(crop.seconds - 1.);
            farm.interact(at);
            assert_eq!(farm.produce[i], 0);
            farm.grow(1.);
            farm.interact(at);
            assert_eq!(farm.produce[i], 1);
            assert!(farm.plots.cells()[i].is_none());
            farm.trade(3 + i);
            farm.trade(3 + i);
            assert_eq!(farm.coins, 12 + crop.value);
            assert_eq!(farm.produce[i], 0);
            farm.trade(i);
            assert_eq!(farm.seeds[i], stock);
            assert_eq!(farm.coins, 12 + crop.value - crop.cost);
        }
    }
    #[test]
    fn empty_bag_does_not_create_free_goods() {
        let mut farm = Farm::new();
        farm.seeds = [0; 3];
        farm.coins = 0;
        farm.interact(farm.position(0));
        assert!(farm.plots.cells()[0].is_none());
        for i in 0..8 {
            farm.trade(i);
        }
        assert_eq!(farm.coins, 0);
        assert_eq!(farm.seeds, [0; 3]);
        farm.fish = 1;
        farm.crystals = 1;
        for _ in 0..2 {
            farm.trade(6);
            farm.trade(7);
        }
        assert_eq!(farm.coins, FISH_PRICE + GEM_PRICE);
        assert_eq!((farm.fish, farm.crystals), (0, 0));
    }
}
