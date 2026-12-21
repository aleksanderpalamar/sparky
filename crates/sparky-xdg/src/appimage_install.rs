use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::appimage::{desktop_name, rewrite, slug};
use crate::desktop_entry::DesktopEntry;
use crate::origin::Mounted;

const ICON_EXTENSIONS: [&str; 3] = ["png", "svg", "xpm"];
const DIR_ICON: &str = ".DirIcon";
const PNG_SIGNATURE: &[u8] = b"\x89PNG";

pub fn integrate(found: &Mounted, data_home: &Path) -> io::Result<Option<PathBuf>> {
    let (Some(mount), Some(slug)) = (found.mount.as_deref(), slug(&found.image)) else {
        return Ok(None);
    };
    let target = data_home.join("applications").join(desktop_name(&slug));
    if points_to(&target, &found.image) {
        return Ok(None);
    }
    let Some(original) = bundled_entry(mount)? else {
        return Ok(None);
    };
    let icon = copy_icon(mount, &original, &data_home.join("sparky/appimage"), &slug)?;
    let Some(text) = rewrite(&original, &found.image, icon.as_deref()) else {
        return Ok(None);
    };
    write_atomically(&target, &text)?;
    Ok(Some(target))
}

fn points_to(target: &Path, image: &Path) -> bool {
    let Ok(text) = fs::read_to_string(target) else {
        return false;
    };
    DesktopEntry::parse(&text)
        .and_then(|entry| entry.try_exec)
        .is_some_and(|path| Path::new(&path) == image)
}

pub fn data_home() -> Option<PathBuf> {
    let configured = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    configured.or_else(|| {
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        Some(home.join(".local/share"))
    })
}

fn bundled_entry(mount: &Path) -> io::Result<Option<String>> {
    let mut entries: Vec<PathBuf> = fs::read_dir(mount)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "desktop")
        })
        .collect();
    entries.sort();
    Ok(entries
        .iter()
        .find_map(|path| fs::read_to_string(path).ok()))
}

fn copy_icon(
    mount: &Path,
    original: &str,
    folder: &Path,
    slug: &str,
) -> io::Result<Option<PathBuf>> {
    let Some((source, extension)) = bundled_icon(mount, original) else {
        return Ok(None);
    };
    fs::create_dir_all(folder)?;
    let target = folder.join(format!("{slug}.{extension}"));
    fs::copy(source, &target)?;
    Ok(Some(target))
}

fn bundled_icon(mount: &Path, original: &str) -> Option<(PathBuf, &'static str)> {
    let name = DesktopEntry::parse(original)?
        .icon
        .filter(|name| !name.is_empty());
    let named = name.and_then(|name| {
        ICON_EXTENSIONS.iter().find_map(|extension| {
            let path = mount.join(format!("{name}.{extension}"));
            path.is_file().then_some((path, *extension))
        })
    });
    named.or_else(|| dir_icon(mount))
}

fn dir_icon(mount: &Path) -> Option<(PathBuf, &'static str)> {
    let path = mount.join(DIR_ICON);
    let bytes = fs::read(&path).ok()?;
    let extension = match bytes.starts_with(PNG_SIGNATURE) {
        true => "png",
        false => "svg",
    };
    Some((path, extension))
}

fn write_atomically(target: &Path, text: &str) -> io::Result<()> {
    let folder = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(folder)?;
    let partial = target.with_extension("desktop.partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, target)
}
