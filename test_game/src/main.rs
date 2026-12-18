#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod game;
mod scene;
use veyra::{WindowConfig, run_game};
fn main() {
    run_game(
        WindowConfig::new("Veyra Engine | Prism Break", 1152, 768),
        game::PrismBreak::new(),
    );
}
