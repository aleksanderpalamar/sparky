use std::io;
use std::path::{Path, PathBuf};

use crate::catalog::{Context, Icon};
use crate::index::index_theme;
use crate::paint::Paint;

const INDEX: &str = "index.theme";

pub trait Shelf {
    fn put(&self, relative: &Path, contents: &str) -> io::Result<()>;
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

fn location(icon: &Icon) -> PathBuf {
    Path::new(icon.context.folder()).join(format!("{}.svg", icon.name))
}
