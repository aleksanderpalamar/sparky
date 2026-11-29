use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::domain::properties::Contents;
use crate::ports::Measurer;

pub struct DiskMeasure;

#[derive(Default)]
struct Tally {
    items: u64,
    bytes: u64,
    partial: bool,
}

impl Measurer for DiskMeasure {
    fn measure(&self, roots: &[PathBuf], cancel: &AtomicBool) -> Contents {
        let mut tally = Tally::default();
        let mut pending: Vec<PathBuf> = Vec::new();
        for root in roots {
            match root_metadata(root) {
                Ok(meta) if meta.is_dir() => pending.push(root.clone()),
                Ok(meta) => tally.bytes += meta.len(),
                Err(_) => tally.partial = true,
            }
        }
        if roots.len() > 1 {
            tally.items += roots.len() as u64;
        }
        if let [only] = roots
            && denied(only)
        {
            return Contents::Denied;
        }
        while let Some(folder) = pending.pop() {
            if cancel.load(Ordering::SeqCst) {
                return Contents::Counting;
            }
            visit(&folder, &mut tally, &mut pending);
        }
        Contents::Counted {
            items: tally.items,
            bytes: tally.bytes,
            partial: tally.partial,
        }
    }
}

fn denied(path: &Path) -> bool {
    root_metadata(path).is_ok_and(|meta| meta.is_dir())
        && fs::read_dir(path).is_err_and(|error| error.kind() == ErrorKind::PermissionDenied)
}

fn root_metadata(path: &Path) -> std::io::Result<fs::Metadata> {
    fs::metadata(path).or_else(|_| fs::symlink_metadata(path))
}

fn visit(folder: &Path, tally: &mut Tally, pending: &mut Vec<PathBuf>) {
    let Ok(children) = fs::read_dir(folder) else {
        tally.partial = true;
        return;
    };
    for child in children {
        let Ok(child) = child else {
            tally.partial = true;
            continue;
        };
        tally.items += 1;
        match child.metadata() {
            Ok(meta) if meta.is_dir() => pending.push(child.path()),
            Ok(meta) => tally.bytes += meta.len(),
            Err(_) => tally.partial = true,
        }
    }
}
