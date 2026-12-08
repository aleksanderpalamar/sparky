use std::path::{Path, PathBuf};

use crate::paint::{Paint, Role};
use crate::raster_art::tiles;
use crate::tones::stops;
use crate::vector_art::{recolor, wrap};

const APPS: &[&str] = &[
    "code",
    "code-oss",
    "visual-studio-code",
    "jetbrains-webstorm",
    "webstorm",
    "com.slack.Slack",
    "slack",
    "md.obsidian.Obsidian",
    "obsidian",
    "chatgpt",
    "org.gimp.GIMP",
    "gimp",
    "google-chrome",
    "com.google.Chrome",
    "firefox",
    "org.mozilla.firefox",
    "spotify",
    "com.spotify.Client",
    "steam",
    "com.valvesoftware.Steam",
    "epic-games-launcher",
    "com.obsproject.Studio",
    "obs",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Named(String),
    File(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    pub source: Source,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Svg,
    Png,
}

impl Format {
    pub fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()? {
            "svg" => Some(Format::Svg),
            "png" => Some(Format::Png),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Art {
    Vector(String),
    Raster(Vec<(u32, Vec<u8>)>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Original {
    pub name: String,
    pub format: Format,
    pub bytes: Vec<u8>,
}

pub fn target(desktop_id: &str, icon: &str) -> Option<Target> {
    if !APPS.contains(&desktop_id) {
        return None;
    }
    let path = Path::new(icon);
    Some(match path.is_absolute() {
        true => Target {
            name: desktop_id.to_owned(),
            source: Source::File(path.to_path_buf()),
        },
        false => Target {
            name: icon.to_owned(),
            source: Source::Named(icon.to_owned()),
        },
    })
}

pub fn artwork(paint: &Paint, original: &Original) -> Option<Art> {
    let stops = stops(paint);
    let tile = paint.color(Role::Raised);
    match original.format {
        Format::Svg => {
            let text = std::str::from_utf8(&original.bytes).ok()?;
            Some(Art::Vector(wrap(tile, &recolor(text, &stops))))
        }
        Format::Png => tiles(&original.bytes, tile, &stops).map(Art::Raster),
    }
}
