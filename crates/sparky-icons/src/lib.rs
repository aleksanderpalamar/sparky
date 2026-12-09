pub mod catalog;
pub mod folder;
pub mod index;
pub mod install;
pub mod location;
pub mod originals;
pub mod paint;
pub mod raster_art;
pub mod third_party;
pub mod third_party_mode;
pub mod tones;
pub mod vector_art;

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
mod originals_tests;
#[cfg(test)]
mod paint_tests;
#[cfg(test)]
mod raster_art_tests;
#[cfg(test)]
mod shipped_tests;
#[cfg(test)]
mod third_party_mode_tests;
#[cfg(test)]
mod third_party_tests;
#[cfg(test)]
mod tones_tests;
#[cfg(test)]
mod vector_art_tests;

use std::io;

use crate::catalog::all;
use crate::folder::FolderShelf;
use crate::install::{install, share_apps};
use crate::location::Targets;
use crate::paint::Paint;
use crate::third_party::Original;
use crate::third_party_mode::{ThirdParty, place_artwork};

pub const THEME: &str = "Sparky";

pub fn refresh(
    targets: &Targets,
    paint: &Paint,
    originals: &[Original],
    third_party: ThirdParty,
) -> io::Result<()> {
    let icons = all();
    let theme = FolderShelf::new(targets.theme.clone());
    install(&theme, paint, &icons)?;
    place_artwork(&theme, paint, originals, third_party)?;
    share_apps(&FolderShelf::new(targets.hicolor.clone()), paint, &icons)
}
