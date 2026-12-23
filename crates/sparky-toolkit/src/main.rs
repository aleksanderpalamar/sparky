use std::fs;
use std::process::ExitCode;

use sparky_theme::Palette;
use sparky_theme::locations::color_files_from_env;
use sparky_toolkit::{install, targets_from_env};

fn main() -> ExitCode {
    match install(&targets_from_env(), &current_palette()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sparky-toolkit: {error}");
            ExitCode::FAILURE
        }
    }
}

fn current_palette() -> Palette {
    color_files_from_env()
        .iter()
        .find_map(|path| fs::read_to_string(path).ok())
        .map(|contents| Palette::from_colors(&contents))
        .unwrap_or(Palette::SPARKY)
}
