use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::settings::Settings;
use crate::store::SettingsStore;

const FILE: &str = "sparky/pomodoro.json";

pub struct SettingsFile {
    path: PathBuf,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    focus: u32,
    short_break: u32,
    long_break: u32,
    cycles: u32,
    auto_breaks: bool,
    sound: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Stored::from(Settings::default())
    }
}

impl From<Settings> for Stored {
    fn from(settings: Settings) -> Self {
        Self {
            focus: settings.focus.into(),
            short_break: settings.short_break.into(),
            long_break: settings.long_break.into(),
            cycles: settings.cycles.into(),
            auto_breaks: settings.auto_breaks,
            sound: settings.sound,
        }
    }
}

impl From<Stored> for Settings {
    fn from(stored: Stored) -> Self {
        Settings {
            focus: narrow(stored.focus),
            short_break: narrow(stored.short_break),
            long_break: narrow(stored.long_break),
            cycles: narrow(stored.cycles),
            auto_breaks: stored.auto_breaks,
            sound: stored.sound,
        }
        .clamped()
    }
}

fn narrow(value: u32) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

impl SettingsFile {
    pub fn new(config: &Path) -> Self {
        Self {
            path: config.join(FILE),
        }
    }

    pub fn from_env() -> Self {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .unwrap_or_default();
        Self::new(&config)
    }

    fn located(&self, error: impl std::fmt::Display) -> String {
        format!("{}: {error}", self.path.display())
    }
}

impl SettingsStore for SettingsFile {
    fn load(&self) -> Result<Option<Settings>, String> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(self.located(error)),
        };
        let stored: Stored = serde_json::from_str(&text).map_err(|error| self.located(error))?;
        Ok(Some(stored.into()))
    }

    fn save(&self, settings: &Settings) -> Result<(), String> {
        let text = serde_json::to_string_pretty(&Stored::from(*settings))
            .map_err(|error| self.located(error))?;
        replace(&self.path, &text).map_err(|error| self.located(error))
    }
}

fn replace(path: &Path, contents: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let staged = path.with_extension("new");
    fs::write(&staged, contents)?;
    fs::rename(&staged, path)
}
