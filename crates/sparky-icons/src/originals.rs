use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use sparky_xdg::applications::installed_entries;
use sparky_xdg::desktop_entry::DesktopEntry;
use sparky_xdg::icons::{IconTheme, find_in, icon_roots};

use crate::third_party::{Format, Original, Source, Target, target};

const FALLBACK_THEME: &str = "hicolor";
const PIXELS: u32 = 256;
const SCALABLE: &str = "scalable/apps";

pub fn system_originals() -> Vec<Original> {
    let roots = icon_roots();
    let pixmaps: Vec<PathBuf> = roots
        .iter()
        .filter(|root| root.file_name().is_some_and(|name| name == "icons"))
        .filter_map(|root| root.parent().map(|parent| parent.join("pixmaps")))
        .collect();
    let theme = IconTheme::with_size(roots.clone(), FALLBACK_THEME, PIXELS);
    originals_from_roots(installed_entries(), &theme, &roots, &pixmaps)
}

pub fn originals_from(
    entries: Vec<(String, DesktopEntry)>,
    theme: &IconTheme,
    pixmaps: &[PathBuf],
) -> Vec<Original> {
    originals_from_roots(entries, theme, &[], pixmaps)
}

pub fn originals_from_roots(
    entries: Vec<(String, DesktopEntry)>,
    theme: &IconTheme,
    roots: &[PathBuf],
    pixmaps: &[PathBuf],
) -> Vec<Original> {
    let places = Places {
        theme,
        roots,
        pixmaps,
    };
    let mut seen = BTreeSet::new();
    entries
        .into_iter()
        .filter_map(|(id, entry)| target(&id, entry.icon.as_deref()?))
        .filter(|target| seen.insert(target.name.clone()))
        .filter_map(|target| original(&target, &places))
        .collect()
}

struct Places<'a> {
    theme: &'a IconTheme,
    roots: &'a [PathBuf],
    pixmaps: &'a [PathBuf],
}

fn original(target: &Target, places: &Places) -> Option<Original> {
    let path = match &target.source {
        Source::File(path) => path.clone(),
        Source::Named(name) => located(name, places)?,
    };
    Some(Original {
        name: target.name.clone(),
        format: Format::of(&path)?,
        bytes: fs::read(&path).ok()?,
    })
}

fn located(name: &str, places: &Places) -> Option<PathBuf> {
    if Path::new(name).components().count() != 1 {
        return None;
    }
    vector(name, places.roots)
        .or_else(|| places.theme.resolve(&[name]))
        .or_else(|| {
            places
                .pixmaps
                .iter()
                .find_map(|directory| find_in(directory, name))
        })
}

fn vector(name: &str, roots: &[PathBuf]) -> Option<PathBuf> {
    roots
        .iter()
        .map(|root| {
            root.join(FALLBACK_THEME)
                .join(SCALABLE)
                .join(format!("{name}.svg"))
        })
        .find(|path| path.is_file())
}
