mod game;

use veyra::{
    ActiveBackend, Input, RenderBackend, RenderFrame, RenderGame, WindowConfig, run_render_game,
};
use wgpu_probe::{BG, H, W, adapter, checked};

struct ProbeApp {
    game: game::Game,
    once: bool,
    rendered_once: bool,
}

impl RenderGame for ProbeApp {
    fn backend_ready(&mut self, backend: &ActiveBackend) {
        println!("{backend}");
    }

    fn update(&mut self, dt: f32, input: &Input) {
        self.game.update(dt, input);
    }

    fn render(&mut self, frame: &mut RenderFrame<'_>) {
        self.game.draw(frame);
        self.rendered_once = true;
    }

    fn exit_requested(&self) -> bool {
        self.once && self.rendered_once
    }
}

fn parse_args() -> Result<(RenderBackend, bool, bool), String> {
    let mut backend = RenderBackend::Auto;
    let mut once = false;
    let mut check = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--once" => once = true,
            "--check" => check = true,
            "--backend" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--backend verwacht auto, gpu of canvas".to_string())?;
                backend = parse_backend(&value)?;
            }
            _ if arg.starts_with("--backend=") => {
                backend = parse_backend(&arg["--backend=".len()..])?;
            }
            other => {
                return Err(format!(
                    "Onbekende optie `{other}` (gebruik --once, --check of --backend auto|gpu|canvas)"
                ));
            }
        }
    }
    Ok((backend, once, check))
}

fn parse_backend(value: &str) -> Result<RenderBackend, String> {
    match value {
        "auto" => Ok(RenderBackend::Auto),
        "gpu" => Ok(RenderBackend::Gpu),
        "canvas" | "software" => Ok(RenderBackend::Canvas),
        _ => Err(format!(
            "Ongeldige backend `{value}` (kies auto, gpu of canvas)"
        )),
    }
}

fn main() {
    let (backend, once, check) = match parse_args() {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };

    if check || (once && backend != RenderBackend::Canvas) {
        checked(
            &adapter(None, &veyra::gpu::create_instance()),
            wgpu::TextureFormat::Rgba8Unorm,
        );
        if check {
            return;
        }
    }

    let config = WindowConfig::new(
        "ION WAKE   /   WASD or arrows: move    SPACE: fire    R: restart",
        896,
        504,
    )
    .with_logical_size(W, H)
    .with_clear_color(BG)
    .with_target_fps(if once { None } else { Some(60) })
    .with_backend(backend);

    let app = ProbeApp {
        game: game::Game::new(),
        once,
        rendered_once: false,
    };

    if let Err(err) = run_render_game(config, app) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
