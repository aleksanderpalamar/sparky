use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::domain::system::icons::with_icon_theme;

pub fn write_icons(folder: &Path, icons: &str) -> io::Result<()> {
    let path = folder.join("settings.ini");
    let current = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    fs::create_dir_all(folder)?;
    let mut temporary = tempfile::NamedTempFile::new_in(folder)?;
    temporary.write_all(with_icon_theme(&current, icons).as_bytes())?;
    temporary.flush()?;
    temporary
        .persist(&path)
        .map_err(|error| error.error)
        .map(drop)
}
