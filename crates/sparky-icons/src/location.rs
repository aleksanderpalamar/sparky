use std::env;
use std::path::{Path, PathBuf};

use crate::THEME;

const FALLBACK_THEME: &str = "hicolor";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Targets {
    pub theme: PathBuf,
    pub hicolor: PathBuf,
}

pub fn targets(data_home: Option<&str>, home: &str) -> Targets {
    let data = match data_home.map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) => PathBuf::from(path),
        None => Path::new(home).join(".local/share"),
    };
    let icons = data.join("icons");
    Targets {
        theme: icons.join(THEME),
        hicolor: icons.join(FALLBACK_THEME),
    }
}

pub fn targets_from_env() -> Targets {
    let home = env::var("HOME").unwrap_or_default();
    let data = env::var("XDG_DATA_HOME").ok();
    targets(data.as_deref(), &home)
}
