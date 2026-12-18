mod art;
mod game;
mod performance;
mod scene;
use veyra::{WindowConfig, run_game};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let limit = match performance::parse_args(&args) {
        Ok(performance::Launch::Run(limit)) => limit,
        Ok(performance::Launch::Help) => {
            println!(
                "Willowbrook Farm\nGebruik: cargo run -p farming_test_game -- --fps 144\n--fps 1..1000 | unlimited (standaard: 60)\nDe FPS-limiet geldt vanaf het starten; de huidige engine-API biedt geen runtime-wijziging."
            );
            return;
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    run_game(
        WindowConfig::new("Veyra Engine | Willowbrook Farm", 1440, 960).with_target_fps(limit),
        game::Farm::new(limit),
    );
}
