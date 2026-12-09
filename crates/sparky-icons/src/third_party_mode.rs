use std::io;

use crate::install::{Shelf, install_artwork, raster_path, vector_path};
use crate::paint::Paint;
use crate::raster_art::SIZES;
use crate::third_party::Original;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThirdParty {
    Tinted,
    Original,
}

impl ThirdParty {
    pub fn from_setting(tinted: bool) -> Self {
        match tinted {
            true => Self::Tinted,
            false => Self::Original,
        }
    }

    pub fn from_config(contents: Option<&str>) -> Self {
        let tinted = contents
            .and_then(|text| sparky_config::parse(text).ok())
            .is_none_or(|config| config.dock.tinted_icons);
        Self::from_setting(tinted)
    }
}

pub fn place_artwork(
    shelf: &impl Shelf,
    paint: &Paint,
    originals: &[Original],
    mode: ThirdParty,
) -> io::Result<()> {
    match mode {
        ThirdParty::Tinted => install_artwork(shelf, paint, originals),
        ThirdParty::Original => originals
            .iter()
            .try_for_each(|original| remove_artwork(shelf, &original.name)),
    }
}

fn remove_artwork(shelf: &impl Shelf, name: &str) -> io::Result<()> {
    shelf.remove(&vector_path(name))?;
    SIZES
        .iter()
        .try_for_each(|size| shelf.remove(&raster_path(name, *size)))
}
