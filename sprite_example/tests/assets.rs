use std::path::Path;
use veyra::{AssetStore, Atlas, Canvas, Vec2};

#[test]
fn load_cache_and_regions_are_checked() {
    let mut store = AssetStore::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
    let a = store.load("Tilesets/Grass_free.png").unwrap();
    let b = store.load("Tilesets/./Grass_free.png").unwrap();
    assert_eq!(a, b);
    assert_eq!(store.len(), 1);
    let atlas = Atlas::new(&store, a, (16, 16), (0, 0)).unwrap();
    assert!(atlas.sprite(&store, 8, 0).is_ok());
    assert!(atlas.sprite(&store, 9, 0).is_err());
    let partial = Atlas::new(&store, a, (17, 16), (0, 0)).unwrap();
    assert_eq!(partial.columns(), 8);
    assert!(partial.sprite(&store, 7, 0).is_ok());
    assert!(partial.sprite(&store, 8, 0).is_err());
    assert!(Atlas::new(&store, a, (0, 16), (0, 0)).is_err());
    assert!(
        store
            .load("missing.png")
            .unwrap_err()
            .contains("missing.png")
    );
}
#[test]
fn rgba_alpha_is_preserved() {
    let mut store = AssetStore::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
    let id = store.load("Character/Boy/Idle/idle_down.png").unwrap();
    let t = store.texture(id).unwrap();
    assert_eq!(t.pixels[0] >> 24, 0);
    assert!(t.pixels.iter().any(|p| p >> 24 == 255));
}
#[test]
fn clipping_and_flip_are_safe() {
    let mut store =
        AssetStore::new(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sprites"));
    let id = store.load("Tilesets/Grass_free.png").unwrap();
    let s = store
        .sprite(
            id,
            veyra::Region {
                x: 16,
                y: 0,
                width: 16,
                height: 16,
            },
            (0, 0),
        )
        .unwrap();
    let mut c = Canvas::new(16, 16);
    c.draw_sprite(&store, s, Vec2::new(0., 0.), false);
    let original = c.pixels.clone();
    c.draw_sprite(&store, s, Vec2::new(0., 0.), true);
    for y in 0..16 {
        for x in 0..16 {
            assert_eq!(c.pixels[y * 16 + x], original[y * 16 + 15 - x]);
        }
    }
    c.draw_sprite(&store, s, Vec2::new(-100., -100.), false);
    c.draw_sprite(&store, s, Vec2::new(-8., -8.), false);
}

#[test]
fn depth_and_transparency_use_the_engine_renderer() {
    use veyra::{SpriteDraw, Texture};
    let mut store = AssetStore::default();
    let mut pixel = |color| {
        let id = store.insert_texture(Texture {
            width: 1,
            height: 1,
            pixels: vec![color],
        });
        store.full_sprite(id, (0, 0)).unwrap()
    };
    let front = pixel(0x80ff0000);
    let back = pixel(0xff0000ff);
    let mut queue = [
        SpriteDraw::new(front, Vec2::ONE).with_depth(2.),
        SpriteDraw::new(back, Vec2::ONE),
    ];
    let mut frame = Canvas::new(1, 1);
    frame.draw_sprites_sorted(&store, &mut queue, Vec2::ONE);
    assert_eq!(frame.pixels[0], 0x80007f);
}
