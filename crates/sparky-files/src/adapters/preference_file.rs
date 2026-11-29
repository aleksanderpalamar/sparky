use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::io::Write;
use std::path::{Path, PathBuf};

use rustix::fs::{FlockOperation, flock};

use sparky_config::{Editor, FileManager};

use crate::domain::order::Folders;
use crate::domain::preferences::{Click, Preferences};
use crate::domain::zoom::{MAX, MIN, Zooms};
use crate::ports::PreferenceStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Manager,
    Chooser,
}

impl Section {
    fn name(self) -> &'static str {
        match self {
            Section::Manager => sparky_config::file_manager::FILES,
            Section::Chooser => sparky_config::file_manager::FILE_CHOOSER,
        }
    }
}

pub struct PreferenceFile {
    file: PathBuf,
    section: Section,
}

impl PreferenceFile {
    pub fn new(file: PathBuf, section: Section) -> Self {
        Self { file, section }
    }

    pub fn from_env(section: Section) -> Self {
        let home = std::env::var("HOME").unwrap_or_default();
        let config = std::env::var("XDG_CONFIG_HOME").ok();
        Self::new(sparky_config::files_path(config.as_deref(), &home), section)
    }

    fn read(&self) -> Result<String, String> {
        match fs::read_to_string(&self.file) {
            Ok(text) => Ok(text),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(error) => Err(error.to_string()),
        }
    }
}

impl PreferenceStore for PreferenceFile {
    fn load(&self) -> Result<Preferences, String> {
        let config =
            sparky_config::parse_files(&self.read()?).map_err(|error| error.to_string())?;
        Ok(match self.section {
            Section::Manager => preferences(config.files),
            Section::Chooser => preferences(config.file_chooser),
        })
    }

    fn save(&self, preferences: &Preferences) -> Result<(), String> {
        let parent = self.file.parent().ok_or("invalid config directory")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let _lock = lock(&self.file)?;
        let current = self.read()?;
        sparky_config::parse_files(&current).map_err(|error| error.to_string())?;
        let mut editor = Editor::parse(&current).map_err(|error| error.to_string())?;
        let section = self.section.name();
        editor.set_flag(
            section,
            "folders_first",
            preferences.folders == Folders::First,
        );
        editor.set_flag(section, "single_click", preferences.click == Click::Single);
        editor.set_number(section, "zoom_grid", i32::from(preferences.zooms.grid));
        editor.set_number(section, "zoom_list", i32::from(preferences.zooms.list));
        let mut staged =
            tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
        staged
            .write_all(editor.contents().as_bytes())
            .map_err(|error| error.to_string())?;
        staged
            .persist(&self.file)
            .map(drop)
            .map_err(|error| error.to_string())
    }
}

fn preferences(section: FileManager) -> Preferences {
    Preferences {
        folders: match section.folders_first {
            true => Folders::First,
            false => Folders::Mixed,
        },
        click: match section.single_click {
            true => Click::Single,
            false => Click::Double,
        },
        zooms: Zooms {
            grid: section.zoom_grid.clamp(MIN, MAX),
            list: section.zoom_list.clamp(MIN, MAX),
        },
    }
}

fn lock(file: &Path) -> Result<File, String> {
    let held = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(file.with_extension("toml.lock"))
        .map_err(|error| error.to_string())?;
    flock(&held, FlockOperation::LockExclusive).map_err(|error| error.to_string())?;
    Ok(held)
}
