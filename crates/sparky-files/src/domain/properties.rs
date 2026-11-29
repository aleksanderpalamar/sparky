use std::path::PathBuf;
use std::time::SystemTime;

use crate::domain::entry::Kind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contents {
    None,
    Counting,
    Counted {
        items: u64,
        bytes: u64,
        partial: bool,
    },
    Denied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checksum {
    None,
    Available,
    Calculating,
    Done(String),
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Properties {
    pub path: PathBuf,
    pub kind: Kind,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub accessed: Option<SystemTime>,
    pub created: Option<SystemTime>,
    pub permissions: u32,
    pub selected: usize,
    pub contents: Contents,
    pub checksum: Checksum,
    pub modes: Vec<(PathBuf, u32)>,
}

impl Properties {
    pub fn selection(folder: PathBuf, selected: usize) -> Self {
        Self {
            path: folder,
            kind: Kind::Directory,
            size: 0,
            modified: None,
            accessed: None,
            created: None,
            permissions: 0,
            selected,
            contents: Contents::Counting,
            checksum: Checksum::None,
            modes: Vec::new(),
        }
    }
}
