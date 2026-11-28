use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use sparky_config::{Editor, FileManager};

use crate::domain::order::Folders;
use crate::domain::preferences::{Click, Preferences, Recents};
use crate::domain::typing::Typing;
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
        let mut editor = Editor::parse(&self.read()?).map_err(|error| error.to_string())?;
        let section = self.section.name();
        editor.set_flag(
            section,
            "folders_first",
            preferences.folders == Folders::First,
        );
        editor.set_flag(section, "single_click", preferences.click == Click::Single);
        editor.set_number(section, "zoom_grid", i32::from(preferences.zooms.grid));
        editor.set_number(section, "zoom_list", i32::from(preferences.zooms.list));
        editor.set_text(section, "typing", Some(typing_name(preferences.typing)));
        editor.set_flag(
            section,
            "show_recents",
            preferences.recents == Recents::Shown,
        );
        let parent = self.file.parent().ok_or("invalid config directory")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let temporary = self.file.with_extension("toml.new");
        fs::write(&temporary, editor.contents()).map_err(|error| error.to_string())?;
        fs::rename(&temporary, &self.file).map_err(|error| error.to_string())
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
        recents: match section.show_recents {
            true => Recents::Shown,
            false => Recents::Hidden,
        },
        typing: match section.typing {
            sparky_config::Typing::Shortcuts => Typing::Shortcuts,
            sparky_config::Typing::Search => Typing::Search,
            sparky_config::Typing::Path => Typing::Path,
            sparky_config::Typing::Prefix => Typing::Prefix,
        },
    }
}

fn typing_name(typing: Typing) -> &'static str {
    match typing {
        Typing::Shortcuts => sparky_config::Typing::Shortcuts,
        Typing::Search => sparky_config::Typing::Search,
        Typing::Path => sparky_config::Typing::Path,
        Typing::Prefix => sparky_config::Typing::Prefix,
    }
    .name()
}
