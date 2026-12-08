use std::env;
use std::path::{Path, PathBuf};

use crate::THEME;

pub fn target(data_home: Option<&str>, home: &str) -> PathBuf {
    let data = match data_home.map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) => PathBuf::from(path),
        None => Path::new(home).join(".local/share"),
    };
    data.join("icons").join(THEME)
}

pub fn target_from_env() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    let data = env::var("XDG_DATA_HOME").ok();
    target(data.as_deref(), &home)
}
