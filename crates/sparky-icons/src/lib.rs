pub mod catalog;
pub mod folder;
pub mod index;
pub mod install;
pub mod location;
pub mod paint;

#[cfg(test)]
mod catalog_tests;
#[cfg(test)]
mod folder_tests;
#[cfg(test)]
mod index_tests;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod location_tests;
#[cfg(test)]
mod paint_tests;
#[cfg(test)]
mod shipped_tests;

use std::io;

use crate::catalog::all;
use crate::folder::FolderShelf;
use crate::install::{install, share_apps};
use crate::location::Targets;
use crate::paint::Paint;

pub const THEME: &str = "Sparky";

pub fn refresh(targets: &Targets, paint: &Paint) -> io::Result<()> {
    let icons = all();
    install(&FolderShelf::new(targets.theme.clone()), paint, &icons)?;
    share_apps(&FolderShelf::new(targets.hicolor.clone()), paint, &icons)
}
