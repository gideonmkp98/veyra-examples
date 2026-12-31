use veyra::{
    AssetStore, Canvas, Color, GpuRenderer, RenderQueue, Renderer, SpriteDraw, SpriteView, Texture,
    Vec2, gpu::request_adapter,
};

pub const BG: Color = Color::hex(0x171831);
pub const W: u32 = 128;
pub const H: u32 = 72;

pub fn adapter(surface: Option<&wgpu::Surface<'_>>, instance: &wgpu::Instance) -> wgpu::Adapter {
    request_adapter(instance, surface).expect("No compatible graphics adapter")
}

pub fn probe_scene() -> (AssetStore, RenderQueue) {
    let mut assets = AssetStore::new(".");
    let art = [
        "....####....",
        "..##++++##..",
        ".#++++++++#.",
        ".#++o++o++#.",
        "#+++o++o+++#",
        "#++++++++++#",
        "#++*++++*++#",
        "#++++++++++#",
        "#++++++++++#",
        "#++##++##++#",
        ".##..##..##.",
        "............",
    ];
    let pixels = art
        .concat()
        .bytes()
        .map(|p| match p {
            b'#' => 0xff393762,
            b'+' => 0xffffffff,
            b'o' => 0xff181830,
            b'*' => 0xffff8080,
            _ => 0,
        })
        .collect();
    let id = assets.insert_texture(Texture {
        width: 12,
        height: 12,
        pixels,
    });
    let ghost = assets.full_sprite(id, (6, 6)).unwrap();
    let mut draws = RenderQueue::new();
    for (x, y, tint, alpha) in [
        (84., 42., 0xff9dbe, 0.65),
        (44., 42., 0x69ecd6, 1.),
        (64., 29., 0xffcf70, 1.),
    ] {
        draws.push(
            SpriteDraw::new(ghost, Vec2::new(x, y))
                .with_scale(3.)
                .with_tint(Color::hex(tint))
                .with_transparency(alpha),
        );
    }
    (assets, draws)
}

pub fn checked(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> GpuRenderer {
    let mut gpu = GpuRenderer::try_new(adapter, format, W, H, 1024).unwrap();
    let (assets, mut commands) = probe_scene();
    let view = SpriteView::Offset(Vec2::ZERO);
    let mut reference = Canvas::new(W as usize, H as usize);
    reference.clear(BG);
    reference.render_sprites(&assets, commands.sorted(), view);
    gpu.update(|batch| batch.render_sprites(&assets, commands.sorted(), view));
    let worst = gpu.verify(&reference, BG).unwrap();
    println!(
        "Canvas vs GPU: {} pixels, max RGB delta {worst}",
        W * H
    );
    gpu
}

#[test]
#[ignore = "requires a wgpu adapter"]
fn ordered_runs_match_canvas() {
    let adapter = adapter(None, &veyra::gpu::create_instance());
    eprintln!("Probe regression adapter: {:?}", adapter.get_info());
    let mut gpu =
        GpuRenderer::try_new(&adapter, wgpu::TextureFormat::Rgba8Unorm, W, H, 1).unwrap();
    let mut assets = AssetStore::new(".");
    let mut make = |pixels| {
        let id = assets.insert_texture(Texture {
            width: 2,
            height: 2,
            pixels,
        });
        assets.full_sprite(id, (1, 1)).unwrap()
    };
    let a = make(vec![0xffff0000, 0xff00ff00, 0xff0000ff, 0xffffffff]);
    let b = make(vec![0xff00ffff; 4]);
    let draw = |sprite, x| SpriteDraw::new(sprite, Vec2::new(x, 18.)).with_scale(6.);
    let sprites = [
        draw(a, 4.),
        draw(b, -20.),
        draw(a, 15.).with_flip_x(true),
        draw(b, 17.).with_transparency(0.5),
        draw(a, 19.).with_flip_y(true).with_transparency(0.5),
        draw(b, 30.).with_transparency(0.),
    ];
    let view = SpriteView::Offset(Vec2::new(1., 1.));
    let mut canvas = Canvas::new(W as usize, H as usize);
    canvas.clear(BG);
    canvas.render_sprites(&assets, &sprites, view);
    gpu.update(|batch| {
        for part in sprites.chunks(2) {
            batch.render_sprites(&assets, part, view);
        }
    });
    assert_eq!(gpu.draw_calls(), 3);
    assert_eq!(gpu.stats().visible_instances, 4);
    gpu.verify(&canvas, BG).unwrap();
    gpu.update(|_| {});
    assert_eq!(gpu.draw_calls(), 0);
    canvas.clear(BG);
    gpu.verify(&canvas, BG).unwrap();
}
