use super::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub(crate) struct FarmSave {
    coins: u32,
    seeds: [u32; 3],
    produce: [u32; 3],
    fish: u32,
    crystals: u32,
    plots: Vec<Option<Plant>>,
    selected: usize,
}

impl Farm {
    pub fn snapshot(&self) -> FarmSave {
        FarmSave {
            coins: self.coins,
            seeds: self.seeds,
            produce: self.produce,
            fish: self.fish,
            crystals: self.crystals,
            plots: self.plots.cells().to_vec(),
            selected: self.selected,
        }
    }
}

impl FarmSave {
    pub fn restore(self) -> Result<Farm, String> {
        let mut farm = Farm::new();
        if self.plots.len() != farm.plots.len()
            || self.selected >= CROPS.len()
            || self
                .plots
                .iter()
                .flatten()
                .any(|p| p.kind >= CROPS.len() || !p.age.is_finite() || p.age < 0.)
            || self
                .seeds
                .iter()
                .chain(&self.produce)
                .chain([&self.coins, &self.fish, &self.crystals])
                .any(|&v| v > 1_000_000_000)
        {
            return Err("Invalid farm data".into());
        }
        farm.coins = self.coins;
        farm.seeds = self.seeds;
        farm.produce = self.produce;
        farm.fish = self.fish;
        farm.crystals = self.crystals;
        farm.selected = self.selected;
        farm.plots.cells_mut().copy_from_slice(&self.plots);
        Ok(farm)
    }
}
