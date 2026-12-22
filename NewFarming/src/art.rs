use veyra::{AssetStore, Canvas, Region, Sprite, Vec2};
pub struct Art {
    pub store: AssetStore,
    pub trees: [Sprite; 2],
    pub fence: Sprite,
    pub props: Vec<Sprite>,
    pub farmer: Vec<Vec<Sprite>>,
    pub crops: Vec<Vec<Sprite>>,
    pub icons: Vec<Sprite>,
    pub soil: [Sprite; 2],
}
impl Art {
    pub fn new() -> Self {
        let mut store = AssetStore::default();
        macro_rules! load {
            ($path:expr) => {
                store
                    .load_png_bytes(
                        $path,
                        include_bytes!(concat!("../assets/assets/", $path, ".png")),
                    )
                    .unwrap()
            };
        }
        macro_rules! cut {
            ($id:expr,$x:expr,$y:expr,$w:expr,$h:expr) => {
                store
                    .sprite($id, Region::new($x, $y, $w, $h), (0, 0))
                    .unwrap()
            };
        }
        let tree = load!("tiles/tree_01_16x16");
        let trees = [cut!(tree, 0, 32, 32, 32), cut!(tree, 32, 16, 48, 48)];
        let id = load!("tiles/fence_01_16x16");
        let fence = cut!(id, 4, 16, 33, 16);
        let id = load!("objects/objects_01_16x16");
        let props = (0..6).map(|i| cut!(id, i * 16, 32, 16, 16)).collect();
        let id = load!("tiles/ground_01_16x16");
        let soil = [cut!(id, 16, 176, 16, 16), cut!(id, 16, 208, 16, 16)];
        macro_rules! guy {
            ($act:literal,$suffix:literal) => {
                load!(concat!(
                    "characters/males/male_01/",
                    $act,
                    "/male_01_hat_",
                    $act,
                    "_32x32",
                    $suffix
                ))
            };
        }
        let farmer = [
            guy!("idle", ""),
            guy!("walk", "_3frames"),
            guy!("hoe", "_3frames"),
            guy!("water", "_3frames"),
            guy!("shovel", "_3frames"),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            (0..12)
                .map(|j| cut!(id, if i == 0 { 0 } else { j % 3 * 32 }, j / 3 * 32, 32, 32))
                .collect()
        })
        .collect();
        let mut icons = vec![];
        let mut crops = vec![];
        macro_rules! plant {
            ($n:literal,$sz:literal,$frames:literal,$h:expr,$frames_suffix:literal) => {
                let id = load!(concat!(
                    "crops/",
                    $n,
                    "/growth_basic/",
                    $n,
                    "_16x",
                    $sz,
                    "_",
                    $frames,
                    "frames"
                ));
                crops.push((0..6).map(|j| cut!(id, j * 16, 0, 16, $h)).collect());
                let id = load!(concat!(
                    "crops/",
                    $n,
                    "/icon/",
                    $n,
                    "_icon_16x16",
                    $frames_suffix
                ));
                icons.push(cut!(
                    id,
                    if $n == "carrot" || $n == "corn" {
                        16
                    } else {
                        0
                    },
                    0,
                    16,
                    16
                ));
            };
        }
        plant!("carrot", "16", "7", 16, "_2frames");
        plant!("berry", "16", "7", 16, "");
        plant!("corn", "32", "8", 32, "_2frames");
        plant!("pumpkin", "16", "7", 16, "_3frames");
        Self {
            store,
            trees,
            fence,
            props,
            farmer,
            crops,
            icons,
            soil,
        }
    }
    pub fn put(&self, c: &mut Canvas, s: Sprite, x: i32, y: i32) {
        c.draw_sprite(&self.store, s, Vec2::new(x as f32, y as f32), false);
    }
}
