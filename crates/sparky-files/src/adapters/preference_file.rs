use std::fs;
use std::io::ErrorKind;
use std::io::Write;
use std::path::PathBuf;

use sparky_config::{Editor, FileManager};

use crate::adapters::file_lock::exclusive;
use crate::domain::grid::ViewMode;
use crate::domain::order::Folders;
use crate::domain::preferences::{Change, Click, Preferences, Recents};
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

    fn change(&self, change: Change) -> Result<Preferences, String> {
        let parent = self.file.parent().ok_or("invalid config directory")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let _lock = exclusive(&self.file.with_extension("toml.lock"))?;
        let current = self.read()?;
        sparky_config::parse_files(&current).map_err(|error| error.to_string())?;
        let mut editor = Editor::parse(&current).map_err(|error| error.to_string())?;
        edit(&mut editor, self.section.name(), change);
        let updated =
            sparky_config::parse_files(&editor.contents()).map_err(|error| error.to_string())?;
        let mut staged =
            tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
        staged
            .write_all(editor.contents().as_bytes())
            .map_err(|error| error.to_string())?;
        staged
            .persist(&self.file)
            .map_err(|error| error.to_string())?;
        Ok(match self.section {
            Section::Manager => preferences(updated.files),
            Section::Chooser => preferences(updated.file_chooser),
        })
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

fn edit(editor: &mut Editor, section: &str, change: Change) {
    match change {
        Change::Folders(folders) => {
            editor.set_flag(section, "folders_first", folders == Folders::First);
        }
        Change::Click(click) => editor.set_flag(section, "single_click", click == Click::Single),
        Change::Recents(recents) => {
            editor.set_flag(section, "show_recents", recents == Recents::Shown)
        }
        Change::Zoom(ViewMode::Grid, zoom) => {
            editor.set_number(section, "zoom_grid", i32::from(zoom))
        }
        Change::Zoom(ViewMode::List, zoom) => {
            editor.set_number(section, "zoom_list", i32::from(zoom))
        }
        Change::Typing(typing) => editor.set_text(section, "typing", Some(typing_name(typing))),
    }
}
