use std::process::ExitCode;

use sparky_icons::location::target_from_env;
use sparky_theme::{current_palette, current_terminal_palette};

fn main() -> ExitCode {
    let target = target_from_env();
    match sparky_icons::refresh(&target, &current_palette(), &current_terminal_palette()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sparky-icons: {}: {error}", target.display());
            ExitCode::FAILURE
        }
    }
}
