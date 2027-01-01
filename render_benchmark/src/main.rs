use serde::Serialize;
use std::{fs, path::PathBuf, time::Instant};
use veyra::{
    AssetStore, Canvas, Color, GpuRenderer, ParticleConfig, ParticleEmitter, Renderer, SpriteDraw,
    SpriteView, Texture, Vec2, gpu::request_adapter,
};

const BG: Color = Color::hex(0x171831);

const SCENES: [&str; 6] = ["static", "moving", "alpha", "particles", "emitter", "tiles"];
const VIEW: SpriteView = SpriteView::Offset(Vec2::new(0., 0.));

#[derive(Serialize)]
struct Row {
    scene: String,
    height: u32,
    count: usize,
    backend: String,
    draw_calls: Option<usize>,
    max_rgb_delta: Option<u8>,
    fps: f64,
    low: f64,
    ms: f64,
    p99: f64,
    cpu_pct: f64,
    rss_mb: Option<u64>,
    gpu_pct: Option<u32>,
    vram_mb: Option<u64>,
    samples: Vec<f64>,
}

fn stats(times: &[f64]) -> (f64, f64, f64, f64) {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = times.len();
    let mean = sorted.iter().sum::<f64>() / n as f64;
    let tail = n.div_ceil(100);
    let slow = sorted[n - tail..].iter().sum::<f64>() / tail as f64;
    (
        1000. / mean,
        1000. / slow,
        mean,
        sorted[(99 * n).div_ceil(100) - 1],
    )
}

fn commands(scene: &str, count: usize, w: u32, h: u32) -> (AssetStore, Vec<SpriteDraw>) {
    let mut assets = AssetStore::new(".");
    let side = if scene == "particles" { 4 } else { 16 };
    let pixels = (0..side * side)
        .map(|i| {
            let x = i % side;
            let y = i / side;
            if scene == "tiles" {
                if x == 0 || y == 0 {
                    0xff123456
                } else {
                    0xff378282
                }
            } else if x + y < side / 4 {
                0
            } else if x < side / 2 {
                0xff60eeee
            } else {
                0xffffbb77
            }
        })
        .collect();
    let id = assets.insert_texture(Texture {
        width: side,
        height: side,
        pixels,
    });
    let sprite = assets.full_sprite(id, (0, 0)).unwrap();
    let mut seed = 42u32;
    let mut next = |limit| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) % limit
    };
    let list = (0..count)
        .map(|i| {
            let (x, y) = if scene == "tiles" {
                let cols = w.div_ceil(16);
                (
                    (i as u32 % cols) * 16,
                    (i as u32 / cols % h.div_ceil(16)) * 16,
                )
            } else {
                (next(w), next(h))
            };
            SpriteDraw::new(sprite, Vec2::new(x as _, y as _)).with_transparency(
                if matches!(scene, "alpha" | "particles") {
                    128. / 255.
                } else {
                    1.
                },
            )
        })
        .collect();
    (assets, list)
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let full = args.iter().any(|a| a == "--full");
    let cpu_only = args.iter().any(|a| a == "--cpu-only");
    let mut out = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("results")
        .join(match (full, cpu_only) {
            (true, false) => "full",
            (false, false) => "quick",
            (true, true) => "cpu-full",
            (false, true) => "cpu-quick",
        });
    if let Some(path) = args.iter().find_map(|arg| arg.strip_prefix("--out=")) {
        out = PathBuf::from(path);
    }
    if args.iter().any(|a| a == "--report") {
        let json =
            fs::read_to_string(out.join("results.json")).expect("Run this benchmark profile first");
        dashboard(&out, &json);
        return;
    }
    let mut frames = if full { 120 } else { 30 };
    for a in &args {
        match a.as_str() {
            "--full" | "--cpu-only" | "--headless" => (),
            arg if arg.starts_with("--out=") => (),
            _ => {
                frames = a
                    .strip_prefix("--frames=")
                    .expect("Use --full --cpu-only --headless --frames=N")
                    .parse::<usize>()
                    .unwrap()
            }
        }
    }
    assert!(frames > 0);
    let adapter = (!cpu_only).then(|| {
        request_adapter(&veyra::gpu::create_instance(), None)
            .expect("No compatible graphics adapter")
    });
    let name = adapter
        .as_ref()
        .map(|a| {
            let i = a.get_info();
            format!("{} / {:?} / {:?}", i.name, i.backend, i.device_type)
        })
        .unwrap_or("Canvas only".into());
    let nv = nvml_wrapper::Nvml::init().ok();
    let driver = adapter.as_ref().map(|adapter| {
        let info = adapter.get_info();
        serde_json::json!({
            "name": info.driver,
            "info": info.driver_info,
            "vendor_id": info.vendor,
            "device_id": info.device,
            "nvidia_version": nv.as_ref().filter(|_| info.vendor == 0x10de)
                .and_then(|nv| nv.sys_driver_version().ok()),
        })
    });
    let meter = nv.as_ref().and_then(|nv| {
        let info = adapter.as_ref()?.get_info();
        (0..nv.device_count().ok()?)
            .filter_map(|i| nv.device_by_index(i).ok())
            .find(|d| d.name().ok().as_ref() == Some(&info.name))
    });
    let mut rows = vec![];

    fs::create_dir_all(&out).unwrap();
    let heights: &[u32] = if full { &[720, 1080, 2160] } else { &[720] };
    let counts: &[usize] = if full {
        &[100, 1000, 10000, 100000]
    } else {
        &[100, 1000]
    };
    for &h in heights {
        let w = h * 16 / 9;
        let mut canvas = Canvas::new(w as _, h as _);
        let mut gpu = adapter.as_ref().map(|a| {
            GpuRenderer::try_new(
                a,
                wgpu::TextureFormat::Rgba8Unorm,
                w,
                h,
                *counts.last().unwrap() as _,
            )
            .unwrap()
        });
        let target = gpu
            .as_ref()
            .map(|g| g.create_target().create_view(&Default::default()));
        for scene in SCENES {
            for &count in counts {
                let is_emitter = scene == "emitter";
                let (assets, base) = if is_emitter {
                    (AssetStore::new("."), Vec::new())
                } else {
                    commands(scene, count, w, h)
                };
                let mut sprites = base.clone();
                canvas.clear(BG);
                if is_emitter {
                    let probe = build_emitter(count, w, h);
                    probe.draw(&mut canvas, None);
                    if let Some(g) = gpu.as_mut() {
                        g.update(|b| probe.draw(b, None));
                    }
                } else {
                    canvas.render_sprites(&assets, &base, VIEW);
                    if let Some(g) = gpu.as_mut() {
                        g.update(|b| b.render_sprites(&assets, &base, VIEW));
                    }
                }
                let max_rgb_delta = gpu.as_mut().map(|g| g.verify(&canvas, BG).unwrap());
                if let Some(delta) = max_rgb_delta {
                    println!("Canvas vs GPU ({w}x{h}, {scene}, {count}): max RGB delta {delta}");
                }
                for use_gpu in [false, true] {
                    if use_gpu && cpu_only {
                        continue;
                    }
                    let backend = if use_gpu { "GPU" } else { "Canvas" };
                    let mut samples = Vec::with_capacity(frames);
                    let mut emitter = is_emitter.then(|| build_emitter(count, w, h));
                    let mut render = |frame: usize| {
                        if let Some(em) = emitter.as_mut() {
                            em.position = Vec2::new(
                                w as f32 * (0.25 + 0.5 * ((frame as f32 * 0.07).sin() * 0.5 + 0.5)),
                                h as f32 * 0.5,
                            );
                            em.update(1.0 / 60.0);
                        } else if matches!(scene, "moving" | "alpha" | "particles") {
                            for (i, (s, b)) in sprites.iter_mut().zip(&base).enumerate() {
                                s.pos.x = (b.pos.x + (frame * (1 + i % 4)) as f32) % w as f32;
                                if scene == "particles" {
                                    s.pos.y = (b.pos.y + (frame * (1 + i % 7)) as f32) % h as f32;
                                }
                            }
                        }
                        let start = Instant::now();
                        if use_gpu {
                            let g = gpu.as_mut().unwrap();
                            if let Some(em) = emitter.as_ref() {
                                g.update(|b| em.draw(b, None));
                            } else {
                                g.update(|b| b.render_sprites(&assets, &sprites, VIEW));
                            }
                            g.draw(target.as_ref().unwrap(), w, h, BG);
                            g.wait().unwrap();
                        } else {
                            canvas.clear(BG);
                            if let Some(em) = emitter.as_ref() {
                                em.draw(&mut canvas, None);
                            } else {
                                canvas.render_sprites(&assets, &sprites, VIEW);
                            }
                            std::hint::black_box(&canvas.pixels);
                        }
                        start.elapsed().as_secs_f64() * 1000.
                    };
                    for i in 0..5 {
                        render(i);
                    }
                    let cpu = cpu_time::ProcessTime::now();
                    let wall = Instant::now();
                    for i in 0..frames {
                        samples.push(render(i));
                    }
                    let cpu_pct = cpu.elapsed().as_secs_f64() * 100. / wall.elapsed().as_secs_f64();
                    let (fps, low, ms, p99) = stats(&samples);
                    println!("{h}p {scene:10} {count:6} {backend:6} {fps:8.1} FPS {ms:7.3} ms");
                    rows.push(Row {
                        scene: scene.into(),
                        height: h,
                        count,
                        backend: backend.into(),
                        max_rgb_delta,
                        draw_calls: if use_gpu {
                            gpu.as_ref().map(GpuRenderer::draw_calls)
                        } else {
                            None
                        },
                        fps,
                        low,
                        ms,
                        p99,
                        cpu_pct,
                        rss_mb: memory_stats::memory_stats().map(|m| m.physical_mem as u64 >> 20),
                        gpu_pct: meter
                            .as_ref()
                            .and_then(|m| m.utilization_rates().ok())
                            .map(|r| r.gpu),
                        vram_mb: meter
                            .as_ref()
                            .and_then(|m| m.memory_info().ok())
                            .map(|r| r.used >> 20),
                        samples,
                    });
                }
            }
        }
    }
    let report = serde_json::json!({"renderer":"instanced","adapter":name,"driver":driver,"os":std::env::consts::OS,"arch":std::env::consts::ARCH,"frames":frames,"release":!cfg!(debug_assertions),"rows":rows});
    let json = report.to_string();
    fs::write(out.join("results.json"), &json).unwrap();
    dashboard(&out, &json);
}
fn dashboard(out: &std::path::Path, json: &str) {
    let baseline = fs::read_to_string(out.join("../baseline/results.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .map_or_else(
            || "null".to_owned(),
            |v| v.to_string().replace('<', "\\u003c"),
        );
    fs::write(
        out.join("index.html"),
        include_str!("dashboard.html")
            .replace("BASELINE", &baseline)
            .replace("RESULTS", &json.replace('<', "\\u003c")),
    )
    .unwrap();
    println!("{}", out.join("index.html").display());
}

fn build_emitter(count: usize, w: u32, h: u32) -> ParticleEmitter {
    let mut emitter = ParticleEmitter::new(
        count,
        ParticleConfig {
            rate: count as f32 * 0.5,
            lifetime: (1.5, 2.5),
            speed: (18.0, 95.0),
            acceleration: Vec2::new(0.0, 22.0),
            start_size: 4.0,
            end_size: 2.0,
            start_color: Color::rgba(96, 238, 238, 190),
            end_color: Color::rgba(255, 145, 90, 90),
            ..Default::default()
        },
    )
    .with_seed(42);
    emitter.position = Vec2::new(w as f32 * 0.5, h as f32 * 0.5);
    emitter.burst(count);
    emitter.update(0.35);
    emitter
}

#[test]
fn slowest_percent() {
    let mut samples = vec![1.; 200];
    samples[0] = 10.;
    samples[1] = 30.;
    let (_, low, _, p99) = stats(&samples);
    assert_eq!(low, 50.);
    assert_eq!(p99, 1.);
}
