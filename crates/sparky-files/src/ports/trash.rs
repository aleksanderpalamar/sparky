use std::ffi::{OsStr, OsString};
use std::io;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Debug, Clone, Default)]
pub struct EmptyReport {
    pub removed: usize,
    pub errors: Vec<String>,
}

pub trait TrashDisks: Send + Sync {
    fn others(&self) -> Vec<std::sync::Arc<dyn TrashStore>>;
}

pub trait TrashStore: Send + Sync {
    fn open(&self) -> io::Result<PathBuf>;

    fn directory(&self) -> PathBuf;

    fn label(&self) -> Option<String> {
        None
    }

    fn deleted(&self, _name: &OsStr) -> Option<SystemTime> {
        None
    }

    fn names(&self) -> io::Result<Vec<OsString>>;

    fn restore(&self, name: &OsStr) -> io::Result<PathBuf>;

    fn empty(&self) -> io::Result<EmptyReport>;
}
