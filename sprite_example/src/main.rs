use sprite_example::game::{Clover, Village};
use std::ffi::OsString;
use std::path::PathBuf;
use veyra::run_game;

struct Assets {
    source: &'static str,
    root: PathBuf,
}

fn path_arg(
    args: &mut impl Iterator<Item = OsString>,
    message: &'static str,
) -> Result<PathBuf, &'static str> {
    args.next().map(PathBuf::from).ok_or(message)
}

#[cfg(feature = "portable")]
fn default_assets() -> Result<Assets, String> {
    let base =
        veyra::paths::resource_dir().map_err(|e| format!("Resourcemap niet gevonden: {e}"))?;
    let root = base.join("assets").join("sprites");
    Ok(Assets {
        source: "portable pakket",
        root,
    })
}

#[cfg(not(feature = "portable"))]
fn default_assets() -> Result<Assets, String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sprites");
    Ok(Assets {
        source: "ontwikkelmap",
        root,
    })
}

fn load(assets: &Assets) -> Result<Village, String> {
    let cause = if assets.root.is_dir() {
        match Village::load(&assets.root) {
            Ok(village) => return Ok(village),
            Err(error) => error,
        }
    } else {
        "spritemap ontbreekt of is geen map".to_string()
    };
    Err(format!(
        "Clover Crossing kon de sprites niet laden.\nBron: {}\nMap: {}\nOorzaak: {cause}\nPak het volledige archief opnieuw uit of kies --assets <spritemap>.",
        assets.source,
        assets.root.display()
    ))
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut assets_override = None;
    let mut fps = None;
    let mut profile = None;
    let mut snapshot = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str().unwrap_or_default() {
            "--profile" => profile = Some(path_arg(&mut args, "--profile requires a directory")?),
            "--assets" => {
                assets_override = Some(path_arg(&mut args, "--assets requires a directory")?)
            }
            "--snapshot" => {
                snapshot = Some(path_arg(
                    &mut args,
                    "--snapshot requires a PNG output path",
                )?)
            }
            "--fps" => {
                let value = args.next().ok_or("--fps requires 1..1000 or unlimited")?;
                let value = value
                    .to_str()
                    .ok_or("--fps requires 1..1000 or unlimited")?;
                fps = Some(if value == "unlimited" {
                    None
                } else {
                    let n = value.parse::<u32>()?;
                    if !(1..=1000).contains(&n) {
                        return Err("FPS must be 1..1000".into());
                    }
                    Some(n)
                });
            }
            "--help" | "-h" => {
                println!(
                    "Clover Crossing\nsprite_example [--fps 60|unlimited] [--profile PATH] [--assets PATH] [--snapshot FILE.png]\nAssets: --assets, else {}\nPerformance: Left/Right 100, Shift 1000, Down/Up 1, automatically uncapped\nEnter start / Tab menu / F or left click mine / WASD move / Shift run / E interact / Q trail / O settings / M map / H help / P pause / Escape exit\nF2 audio, window and keys / F3 profile / F5 saves / F6 debug / F7-F8 select / F9 live / Minus and Equal day speed",
                    if cfg!(feature = "portable") {
                        "assets/sprites next to the game"
                    } else {
                        "the sprites folder of the source checkout"
                    }
                );
                #[cfg(feature = "imgui")]
                println!("F10 toggle Dear ImGui development tools");
                return Ok(());
            }
            _ => {
                return Err(
                    format!("Unknown argument {}; use --help", arg.to_string_lossy()).into(),
                );
            }
        }
    }
    let assets = match assets_override {
        Some(root) => Assets {
            source: "--assets",
            root,
        },
        None => default_assets()?,
    };
    let mut village = load(&assets)?;
    if let Some(cap) = fps {
        village.state.fps_cap = cap;
    }
    if let Some(path) = snapshot {
        village.snapshot(&path)?;
        println!("Saved {}", path.display());
        return Ok(());
    }
    let profile = profile
        .or_else(|| {
            if cfg!(windows) {
                std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
            } else {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join("Library/Application Support"))
            }
            .map(|dir| dir.join("Veyra/CloverCrossing"))
        })
        .ok_or("No profile directory. Use --profile PATH")?;
    let (game, config) = Clover::open(village, profile, fps)?;
    #[cfg(feature = "imgui")]
    let (game, config) = (game.with_tools(), config.with_close_on_escape(false));
    run_game(config, game);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Sprite example: {error}");
        if cfg!(feature = "portable") && std::env::args_os().len() == 1 {
            wait_for_player();
        }
        std::process::exit(1);
    }
}

fn wait_for_player() {
    use std::io::IsTerminal;
    if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
        eprintln!("Druk op Enter om af te sluiten.");
        let _ = std::io::stdin().read_line(&mut String::new());
    }
}
