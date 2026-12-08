use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sparky_theme::{Mode, Rgb};

use crate::paint::{Paint, Role};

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

    fn mime(self) -> &'static str {
        match self {
            Format::Svg => "image/svg+xml",
            Format::Png => "image/png",
        }
    }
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

pub fn artwork(paint: &Paint, original: &Original) -> String {
    let stops = stops(paint);
    let table = |channel: fn(Rgb) -> u8| {
        stops
            .iter()
            .map(|color| format!("{:.3}", f32::from(channel(*color)) / 255.0))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let data = STANDARD.encode(&original.bytes);
    format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">"#,
            r#"<filter id="tons" color-interpolation-filters="sRGB">"#,
            r#"<feColorMatrix type="matrix" values="0.2126 0.7152 0.0722 0 0 0.2126 0.7152 0.0722 0 0 0.2126 0.7152 0.0722 0 0 0 0 0 1 0"/>"#,
            r#"<feComponentTransfer>"#,
            r#"<feFuncR type="table" tableValues="{red}"/>"#,
            r#"<feFuncG type="table" tableValues="{green}"/>"#,
            r#"<feFuncB type="table" tableValues="{blue}"/>"#,
            r#"</feComponentTransfer></filter>"#,
            r#"<rect x="4" y="4" width="56" height="56" fill="{tile}"/>"#,
            r#"<image x="12" y="12" width="40" height="40" href="data:{mime};base64,{data}" filter="url(#tons)"/>"#,
            "</svg>\n"
        ),
        red = table(|color| color.red),
        green = table(|color| color.green),
        blue = table(|color| color.blue),
        tile = paint.color(Role::Raised).hex(),
        mime = original.format.mime(),
        data = data,
    )
}

fn stops(paint: &Paint) -> Vec<Rgb> {
    let accent = paint.color(Role::Accent);
    let foreground = paint.color(Role::Foreground);
    match paint.mode() {
        Mode::Dark => vec![accent, foreground],
        Mode::Light => vec![foreground, accent, paint.color(Role::Background)],
    }
}
