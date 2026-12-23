use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use sparky_theme::Palette;

use crate::{gtk, qt};

pub const BACKUP: &str = ".sparky-backup";

pub struct Targets {
    pub gtk3: PathBuf,
    pub gtk4: PathBuf,
    pub qt: PathBuf,
}

pub fn targets_from_env() -> Targets {
    let home = env::var("HOME").unwrap_or_default();
    let config = env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|path| !path.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(home).join(".config"));
    Targets {
        gtk3: config.join("gtk-3.0"),
        gtk4: config.join("gtk-4.0"),
        qt: config.join("qt6ct"),
    }
}

pub fn install(targets: &Targets, palette: &Palette) -> io::Result<()> {
    install_gtk(&targets.gtk3, palette, gtk::Version::Three)?;
    install_gtk(&targets.gtk4, palette, gtk::Version::Four)?;
    install_qt(&targets.qt, palette)
}

fn install_gtk(folder: &Path, palette: &Palette, version: gtk::Version) -> io::Result<()> {
    replace(
        &folder.join("gtk.css"),
        &gtk::stylesheet(palette, version),
        gtk::MARK,
    )
}

fn install_qt(folder: &Path, palette: &Palette) -> io::Result<()> {
    let scheme = folder.join("colors").join("sparky.conf");
    let style = folder.join("qss").join("sparky.qss");
    write(&scheme, &qt::colors(palette))?;
    write(&style, &qt::stylesheet(palette))?;
    let mark = format!("color_scheme_path={}", scheme.display());
    replace(
        &folder.join("qt6ct.conf"),
        &qt::settings(&scheme, &style),
        &mark,
    )
}

fn replace(path: &Path, contents: &str, mark: &str) -> io::Result<()> {
    keep_original(path, mark)?;
    write(path, contents)
}

fn keep_original(path: &Path, mark: &str) -> io::Result<()> {
    let current = match fs::read_to_string(path) {
        Ok(current) => current,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    let backup = backup_of(path);
    if current.contains(mark) || backup.exists() {
        return Ok(());
    }
    write(&backup, &current)
}

fn backup_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(BACKUP);
    PathBuf::from(name)
}

fn write(path: &Path, contents: &str) -> io::Result<()> {
    let Some(parent) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            path.display().to_string(),
        ));
    };
    fs::create_dir_all(parent)?;
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(contents.as_bytes())?;
    temporary.flush()?;
    temporary
        .persist(path)
        .map_err(|error| error.error)
        .map(drop)
}
