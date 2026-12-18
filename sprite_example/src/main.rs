use sprite_example::game::Village;
use std::path::PathBuf;
use veyra::{WindowConfig, run_game};
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sprites");
    let mut fps = Some(60);
    let mut snapshot = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--assets" => root = PathBuf::from(args.next().ok_or("--assets requires a directory")?),
            "--snapshot" => {
                snapshot = Some(PathBuf::from(
                    args.next().ok_or("--snapshot requires a PNG output path")?,
                ))
            }
            "--fps" => {
                let value = args.next().ok_or("--fps requires 1..1000 or unlimited")?;
                fps = if value == "unlimited" {
                    None
                } else {
                    let n = value.parse::<u32>()?;
                    if !(1..=1000).contains(&n) {
                        return Err("FPS must be 1..1000".into());
                    }
                    Some(n)
                };
            }
            "--help" | "-h" => {
                println!(
                    "Clover Crossing\ncargo run -p sprite_example -- [--fps 60|unlimited] [--assets PATH] [--snapshot FILE.png]\nPerformance: Left/Right 100, Shift 1000, Down/Up 1, use --fps unlimited\nEnter start / Tab menu / F or left click mine / WASD move / Shift run / E interact / Q trail / O settings / M map / H help / P pause / Escape exit"
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument {arg}; use --help").into()),
        }
    }
    let mut village = Village::load(&root)?;
    village.fps_cap = fps;
    if let Some(path) = snapshot {
        village.snapshot(&path)?;
        println!("Saved {}", path.display());
        return Ok(());
    }
    run_game(
        WindowConfig::new("Veyra Engine | Clover Crossing", 1440, 960).with_target_fps(fps),
        village,
    );
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("Sprite example: {error}");
        std::process::exit(1);
    }
}
