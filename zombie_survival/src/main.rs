mod art;
mod game;
mod performance;
mod scene;

use veyra::{WindowConfig, run_game};

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let limit = match performance::parse_args(&args) {
        Ok(performance::Launch::Run(limit)) => limit,
        Ok(performance::Launch::Help) => {
            println!(
                "Dead Signal / Veyra\ncargo run -p zombie_survival -- --fps 60\n--fps 1..1000 | unlimited; default 60\nWASD move, mouse aim, left click fire, R reload, Shift sprint, P pause, Enter start/restart."
            );
            return;
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    run_game(
        WindowConfig::new("Veyra Engine | Dead Signal", 1280, 800).with_target_fps(limit),
        game::Survival::new(limit),
    );
}
