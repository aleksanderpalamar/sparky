use std::path::{Path, PathBuf};

use crate::domain::order::{SortDirection, SortKey};

pub const LIMIT: usize = 999;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remembered {
    pub folder: PathBuf,
    pub key: SortKey,
    pub direction: SortDirection,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SortMemory {
    entries: Vec<Remembered>,
}

impl SortMemory {
    pub fn from_entries(entries: Vec<Remembered>) -> Self {
        let mut memory = Self::default();
        for entry in entries {
            memory.remember(entry.folder, entry.key, entry.direction);
        }
        memory
    }

    pub fn entries(&self) -> &[Remembered] {
        &self.entries
    }

    pub fn recall(&self, folder: &Path) -> Option<(SortKey, SortDirection)> {
        self.entries
            .iter()
            .find(|entry| entry.folder == folder)
            .map(|entry| (entry.key, entry.direction))
    }

    pub fn remember(&mut self, folder: PathBuf, key: SortKey, direction: SortDirection) {
        self.entries.retain(|entry| entry.folder != folder);
        if (key, direction) != (SortKey::default(), SortDirection::default()) {
            self.entries.push(Remembered {
                folder,
                key,
                direction,
            });
        }
        let excess = self.entries.len().saturating_sub(LIMIT);
        self.entries.drain(..excess);
    }
}
