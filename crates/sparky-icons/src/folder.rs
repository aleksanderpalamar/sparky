use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::install::Shelf;

pub struct FolderShelf {
    root: PathBuf,
}

impl FolderShelf {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl Shelf for FolderShelf {
    fn put(&self, relative: &Path, contents: &str) -> io::Result<()> {
        self.put_bytes(relative, contents.as_bytes())
    }

    fn remove(&self, relative: &Path) -> io::Result<()> {
        match fs::remove_file(self.root.join(relative)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            other => other,
        }
    }

    fn put_bytes(&self, relative: &Path, contents: &[u8]) -> io::Result<()> {
        let path = self.root.join(relative);
        let parent = path.parent().unwrap_or(&self.root);
        fs::create_dir_all(parent)?;
        let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
        temporary.write_all(contents)?;
        temporary.flush()?;
        temporary.persist(&path).map_err(|error| error.error)?;
        Ok(())
    }
}
