use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use iced::widget::svg::Handle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    length: u64,
}

#[derive(Default)]
pub struct Vectors {
    entries: HashMap<PathBuf, (Stamp, Handle)>,
}

impl Vectors {
    pub fn handle(&mut self, path: &Path) -> Handle {
        let Some(stamp) = stamp_of(path) else {
            return Handle::from_path(path);
        };
        if let Some((known, handle)) = self.entries.get(path)
            && *known == stamp
        {
            return handle.clone();
        }
        let Ok(bytes) = fs::read(path) else {
            return Handle::from_path(path);
        };
        let handle = Handle::from_memory(bytes);
        self.entries
            .insert(path.to_path_buf(), (stamp, handle.clone()));
        handle
    }
}

fn stamp_of(path: &Path) -> Option<Stamp> {
    let metadata = fs::metadata(path).ok()?;
    Some(Stamp {
        modified: metadata.modified().ok()?,
        length: metadata.len(),
    })
}

static VECTORS: LazyLock<Mutex<Vectors>> = LazyLock::new(Mutex::default);

pub fn handle(path: impl AsRef<Path>) -> Handle {
    let path = path.as_ref();
    match VECTORS.lock() {
        Ok(mut vectors) => vectors.handle(path),
        Err(_) => Handle::from_path(path),
    }
}
