use std::fs;
use std::process::ExitCode;

use sparky_icons::location::targets_from_env;
use sparky_icons::originals::system_originals;
use sparky_icons::paint::Paint;
use sparky_icons::third_party_mode::ThirdParty;
use sparky_theme::locations::color_files_from_env;
use sparky_theme::{Palette, TerminalPalette};

fn main() -> ExitCode {
    let targets = targets_from_env();
    match sparky_icons::refresh(
        &targets,
        &current_paint(),
        &system_originals(),
        third_party(),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sparky-icons: {}: {error}", targets.theme.display());
            ExitCode::FAILURE
        }
    }
}

fn current_paint() -> Paint {
    color_files_from_env()
        .iter()
        .find_map(|path| fs::read_to_string(path).ok())
        .map(|contents| Paint::from_colors(&contents))
        .unwrap_or_else(|| Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY))
}

fn third_party() -> ThirdParty {
    let home = std::env::var("HOME").unwrap_or_default();
    let config = std::env::var("XDG_CONFIG_HOME").ok();
    let path = sparky_config::path(config.as_deref(), &home);
    ThirdParty::from_config(fs::read_to_string(path).ok().as_deref())
}
