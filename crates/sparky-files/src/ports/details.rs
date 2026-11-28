use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use crate::domain::properties::Contents;
use crate::domain::thumbnail::Thumbnail;

pub trait PermissionStore {
    fn mode(&self, path: &Path) -> io::Result<u32>;
    fn set_mode(&self, path: &Path, mode: u32) -> io::Result<()>;
}

pub trait Hasher: Send + Sync {
    fn sha256(&self, path: &Path, cancel: &AtomicBool) -> io::Result<String>;
}

pub trait Measurer: Send + Sync {
    fn measure(&self, roots: &[PathBuf], cancel: &AtomicBool) -> Contents;
}

pub trait PictureSource: Send + Sync {
    fn picture(&self, path: &Path) -> Option<Thumbnail>;
}
