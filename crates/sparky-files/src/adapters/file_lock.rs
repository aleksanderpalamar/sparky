use std::fs::{File, OpenOptions};
use std::path::Path;

use rustix::fs::{FlockOperation, flock};

pub fn exclusive(lock: &Path) -> Result<File, String> {
    let held = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(lock)
        .map_err(|error| error.to_string())?;
    flock(&held, FlockOperation::LockExclusive).map_err(|error| error.to_string())?;
    Ok(held)
}
