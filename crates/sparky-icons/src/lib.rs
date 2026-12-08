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

use std::io;
use std::path::Path;

use crate::catalog::all;
use crate::folder::FolderShelf;
use crate::install::install;
use crate::paint::Paint;

pub const THEME: &str = "Sparky";

pub fn refresh(target: &Path, paint: &Paint) -> io::Result<()> {
    let shelf = FolderShelf::new(target.to_path_buf());
    install(&shelf, paint, &all())
}
