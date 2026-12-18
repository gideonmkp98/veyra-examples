//! Clover Valley pack layout. Pixel coordinates belong here, never in the renderer.
use crate::graphics::{
    animation::Clip,
    assets::{AssetStore, Atlas, Region, Sprite},
};
use std::path::Path;
pub struct Catalog {
    pub store: AssetStore,
    pub grass: Vec<Sprite>,
    pub paths: Vec<Sprite>,
    pub water: Vec<Sprite>,
    pub fences: Vec<Sprite>,
    pub trees: Vec<Sprite>,
    pub houses: Vec<Sprite>,
    pub decor: Vec<Sprite>,
    pub objects: Vec<Sprite>,
    pub crops: Vec<Sprite>,
    pub herb: Sprite,
    pub fish: Vec<Sprite>,
    pub crystal: Sprite,
    pub portrait: Sprite,
    pub mining: Vec<Clip>,
    pub chest: Vec<Sprite>,
    pub player: Vec<Clip>,
    pub pig: Clip,
    pub sheep: Clip,
    pub slime: Clip,
}
fn grid(
    store: &mut AssetStore,
    path: &str,
    cell: (usize, usize),
    pivot: (i32, i32),
) -> Result<Atlas, String> {
    let id = store.load(path)?;
    Atlas::new(store, id, cell, pivot)
}
fn region(
    store: &mut AssetStore,
    path: &str,
    r: (usize, usize, usize, usize),
    pivot: (i32, i32),
) -> Result<Sprite, String> {
    let id = store.load(path)?;
    store.sprite(
        id,
        Region {
            x: r.0,
            y: r.1,
            width: r.2,
            height: r.3,
        },
        pivot,
    )
}
impl Catalog {
    pub fn load(root: &Path) -> Result<Self, String> {
        let mut store = AssetStore::new(root);
        let grass =
            grid(&mut store, "Tilesets/Grass_free.png", (16, 16), (0, 0))?.row(&store, 0, 9)?;
        let path = grid(&mut store, "Tilesets/Path_spring.png", (16, 16), (0, 0))?;
        let mut paths = Vec::new();
        for row in [0, 2, 3] {
            for col in [8, 10, 11] {
                paths.push(path.sprite(&store, col, row)?);
            }
        }
        paths[4] = path.sprite(&store, 9, 2)?;
        let w = grid(&mut store, "Tilesets/Water_free.png", (16, 16), (0, 0))?;
        let mut water = Vec::new();
        for row in 0..3 {
            water.extend(w.row(&store, row, 3)?);
        }
        let f = grid(&mut store, "Tilesets/Fences.png", (16, 16), (8, 14))?;
        let mut fences = Vec::new();
        for row in 0..4 {
            fences.extend(f.row(&store, row, 4)?);
        }
        let mut trees = Vec::new();
        for x in [64, 144, 192] {
            trees.push(region(
                &mut store,
                "Enviroment/Trees/Trees_free.png",
                (x, 16, 48, 64),
                (24, 62),
            )?);
        }
        let mut houses = Vec::new();
        for r in [(24, 16, 64, 80), (104, 16, 64, 80), (56, 112, 80, 112)] {
            houses.push(region(
                &mut store,
                "Buildings/Pre-made/premade-buildings_free.png",
                r,
                (r.2 as i32 / 2, r.3 as i32 - 5),
            )?);
        }
        let d = grid(
            &mut store,
            "Enviroment/Decor/Natural_Decor_free.png",
            (16, 16),
            (8, 14),
        )?;
        let mut decor = Vec::new();
        for row in 0..5 {
            decor.push(d.sprite(&store, 0, row)?);
        }
        let o = grid(
            &mut store,
            "Enviroment/Objects/Objects_free.png",
            (16, 16),
            (8, 14),
        )?;
        let objects = vec![o.sprite(&store, 2, 1)?, o.sprite(&store, 3, 1)?];
        let crop_sheet = grid(
            &mut store,
            "Enviroment/Crops/Crops_free.png",
            (16, 16),
            (8, 14),
        )?;
        let crops = vec![
            crop_sheet.sprite(&store, 8, 1)?,
            crop_sheet.sprite(&store, 8, 3)?,
            crop_sheet.sprite(&store, 20, 1)?,
        ];
        let forage = grid(
            &mut store,
            "Enviroment/Forage/forage_free.png",
            (16, 16),
            (8, 14),
        )?;
        let fish = grid(&mut store, "Items/Fish_free.png", (16, 16), (8, 8))?.row(&store, 0, 6)?
            [2..6]
            .to_vec();
        let herb = forage.sprite(&store, 3, 0)?;
        let crystal = forage.sprite(&store, 1, 0)?;
        let portrait = region(
            &mut store,
            "Character/Portraits/portraits_free.png",
            (16, 16, 32, 32),
            (16, 32),
        )?;
        let mut mining = Vec::new();
        for direction in ["down", "up", "side"] {
            let path = format!("Character/Boy/Minning/minning_{direction}.png");
            let atlas = grid(&mut store, &path, (64, 64), (32, 40))?;
            mining.push(Clip::new(atlas.row(&store, 0, 7)?, 10.)?);
        }
        let chest = grid(
            &mut store,
            "Enviroment/Objects/Chest-Sheet.png",
            (16, 32),
            (8, 30),
        )?
        .row(&store, 0, 5)?;
        let mut player = Vec::new();
        for (action, speed) in [("Idle", 5.), ("Walk", 9.), ("Run", 12.)] {
            for direction in ["down", "up", "side"] {
                let file = format!(
                    "Character/Boy/{action}/{}_{direction}.png",
                    action.to_lowercase()
                );
                let a = grid(&mut store, &file, (64, 64), (32, 40))?;
                player.push(Clip::new(a.row(&store, 0, 6)?, speed)?);
            }
        }
        let a = grid(&mut store, "Animals/Pig/Pig-Sheet.png", (64, 64), (32, 49))?;
        let pig = Clip::new(a.row(&store, 4, 6)?, 6.)?;
        let a = grid(
            &mut store,
            "Animals/Sheep/Sheep-Sheet.png",
            (64, 64),
            (32, 49),
        )?;
        let sheep = Clip::new(a.row(&store, 2, 6)?, 5.)?;
        let a = grid(
            &mut store,
            "Enemies/Slime/Slime-Idle-Sheet.png",
            (64, 64),
            (32, 43),
        )?;
        let slime = Clip::new(a.row(&store, 0, 3)?, 5.)?;
        Ok(Self {
            store,
            grass,
            paths,
            water,
            fences,
            trees,
            houses,
            decor,
            objects,
            crops,
            herb,
            fish,
            crystal,
            portrait,
            mining,
            chest,
            player,
            pig,
            sheep,
            slime,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pack_manifest_loads_all_regions() {
        let c = Catalog::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites")).unwrap();
        assert_eq!(c.player.len(), 9);
        assert_eq!(c.water.len(), 9);
        assert!(c.store.len() > 15);
    }
}
