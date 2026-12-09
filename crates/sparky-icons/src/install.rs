use std::io;
use std::path::{Path, PathBuf};

use crate::catalog::{Context, Icon};
use crate::index::index_theme;
use crate::paint::Paint;
use crate::raster_art::SIZES;
use crate::third_party::{Art, Original, artwork};

const INDEX: &str = "index.theme";

pub trait Shelf {
    fn put(&self, relative: &Path, contents: &str) -> io::Result<()>;
    fn put_bytes(&self, relative: &Path, contents: &[u8]) -> io::Result<()>;
    fn remove(&self, relative: &Path) -> io::Result<()>;
}

pub fn install(shelf: &impl Shelf, paint: &Paint, icons: &[Icon]) -> io::Result<()> {
    shelf.put(Path::new(INDEX), &index_theme())?;
    icons
        .iter()
        .try_for_each(|icon| shelf.put(&location(icon), &paint.fill(icon.template)))
}

pub fn share_apps(shelf: &impl Shelf, paint: &Paint, icons: &[Icon]) -> io::Result<()> {
    icons
        .iter()
        .filter(|icon| icon.context == Context::Apps)
        .try_for_each(|icon| shelf.put(&location(icon), &paint.fill(icon.template)))
}

pub fn install_artwork(
    shelf: &impl Shelf,
    paint: &Paint,
    originals: &[Original],
) -> io::Result<()> {
    originals
        .iter()
        .try_for_each(|original| match artwork(paint, original) {
            None => Ok(()),
            Some(Art::Vector(svg)) => {
                shelf.put(&vector_path(&original.name), &svg)?;
                SIZES
                    .iter()
                    .try_for_each(|size| shelf.remove(&raster_path(&original.name, *size)))
            }
            Some(Art::Raster(tiles)) => {
                tiles.iter().try_for_each(|(size, bytes)| {
                    shelf.put_bytes(&raster_path(&original.name, *size), bytes)
                })?;
                shelf.remove(&vector_path(&original.name))
            }
        })
}

pub(crate) fn vector_path(name: &str) -> PathBuf {
    Path::new(Context::Apps.folder()).join(format!("{name}.svg"))
}

pub(crate) fn raster_path(name: &str, size: u32) -> PathBuf {
    PathBuf::from(format!("{size}x{size}/apps/{name}.png"))
}

fn location(icon: &Icon) -> PathBuf {
    Path::new(icon.context.folder()).join(format!("{}.svg", icon.name))
}
