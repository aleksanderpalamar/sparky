use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use chrono::{Local, TimeZone};

use crate::domain::trash_info::deleted_at;

pub(super) fn deleted(root: &Path, name: &OsStr) -> Option<SystemTime> {
    let mut record = name.to_os_string();
    record.push(".trashinfo");
    let path = root.join("info").join(record);
    if fs::metadata(&path).ok()?.len() > 16 * 1024 {
        return None;
    }
    let moment = deleted_at(&fs::read_to_string(path).ok()?)?;
    Local
        .from_local_datetime(&moment)
        .single()
        .map(SystemTime::from)
}

pub(super) fn safe_directory(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_dir() => Ok(true),
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            crate::i18n::text("trash-invalid-directory"),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

pub(super) fn remove_item(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.file_type().is_dir() {
        return fs::remove_dir_all(path);
    }
    fs::remove_file(path)
}
