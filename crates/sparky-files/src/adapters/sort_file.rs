use std::fs;
use std::io::ErrorKind;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::adapters::file_lock::exclusive;
use crate::adapters::preference_file::Section;
use crate::domain::order::{SortDirection, SortKey};
use crate::domain::sort_memory::{Remembered, SortMemory};
use crate::ports::SortStore;

pub struct SortFile {
    file: PathBuf,
}

impl SortFile {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    pub fn from_env(section: Section) -> Self {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
            })
            .unwrap_or_default();
        let name = match section {
            Section::Manager => "files-sort",
            Section::Chooser => "files-sort-chooser",
        };
        Self::new(state.join("sparky").join(name))
    }
}

impl SortStore for SortFile {
    fn load(&self) -> Result<SortMemory, String> {
        match fs::read_to_string(&self.file) {
            Ok(text) => Ok(SortMemory::from_entries(
                text.lines().filter_map(parse).collect(),
            )),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(SortMemory::default()),
            Err(error) => Err(error.to_string()),
        }
    }

    fn remember(
        &self,
        folder: &Path,
        key: SortKey,
        direction: SortDirection,
    ) -> Result<SortMemory, String> {
        let parent = self.file.parent().ok_or("invalid state directory")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let _lock = exclusive(&self.file.with_extension("lock"))?;
        let mut memory = self.load()?;
        memory.remember(folder.to_path_buf(), key, direction);
        let text: String = memory.entries().iter().filter_map(line).collect();
        let mut staged =
            tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
        staged
            .write_all(text.as_bytes())
            .map_err(|error| error.to_string())?;
        staged
            .persist(&self.file)
            .map_err(|error| error.to_string())?;
        Ok(memory)
    }
}

fn parse(line: &str) -> Option<Remembered> {
    let mut fields = line.splitn(3, '\t');
    let key = match fields.next()? {
        "name" => SortKey::Name,
        "size" => SortKey::Size,
        "modified" => SortKey::Modified,
        "type" => SortKey::Type,
        _ => return None,
    };
    let direction = match fields.next()? {
        "asc" => SortDirection::Ascending,
        "desc" => SortDirection::Descending,
        _ => return None,
    };
    let folder = fields.next().filter(|folder| !folder.is_empty())?;
    Some(Remembered {
        folder: PathBuf::from(folder),
        key,
        direction,
    })
}

fn line(entry: &Remembered) -> Option<String> {
    let folder = entry
        .folder
        .to_str()
        .filter(|folder| !folder.contains('\n'))?;
    let key = match entry.key {
        SortKey::Name => "name",
        SortKey::Size => "size",
        SortKey::Modified => "modified",
        SortKey::Type => "type",
    };
    let direction = match entry.direction {
        SortDirection::Ascending => "asc",
        SortDirection::Descending => "desc",
    };
    Some(format!("{key}\t{direction}\t{folder}\n"))
}
