use std::fs;
use std::io::{ErrorKind, Write};
use std::path::PathBuf;

use crate::adapters::file_lock::exclusive;
use crate::domain::open_habit::{Habit, Habits};
use crate::ports::HabitStore;

pub struct HabitFile {
    file: PathBuf,
}

impl HabitFile {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    pub fn from_env() -> Self {
        let state = std::env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state"))
            })
            .unwrap_or_default();
        Self::new(state.join("sparky/files-open"))
    }

    fn load(&self) -> Result<Habits, String> {
        match fs::read_to_string(&self.file) {
            Ok(text) => Ok(Habits::parse(&text)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Habits::default()),
            Err(error) => Err(error.to_string()),
        }
    }
}

impl HabitStore for HabitFile {
    fn recall(&self, kind: &str) -> Result<Option<Habit>, String> {
        self.load().map(|habits| habits.recall(kind))
    }

    fn remember(&self, kind: &str, habit: Habit) -> Result<(), String> {
        let parent = self.file.parent().ok_or("invalid state directory")?;
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let _lock = exclusive(&self.file.with_extension("lock"))?;
        let mut habits = self.load()?;
        habits.remember(kind, habit);
        let mut staged =
            tempfile::NamedTempFile::new_in(parent).map_err(|error| error.to_string())?;
        staged
            .write_all(habits.text().as_bytes())
            .map_err(|error| error.to_string())?;
        staged
            .persist(&self.file)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}
