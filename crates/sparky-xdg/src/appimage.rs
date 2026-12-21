use std::path::Path;

use crate::desktop_entry::DesktopEntry;

const PREFIX: &str = "sparky-appimage-";
const SUFFIX: &str = ".appimage";
const MAIN_GROUP: &str = "[Desktop Entry]";
const UNSAFE: [char; 5] = ['"', '`', '$', '\\', '\n'];

pub fn slug(image: &Path) -> Option<String> {
    let name = image.file_name()?.to_str()?.to_lowercase();
    let stem = name.strip_suffix(SUFFIX).unwrap_or(&name);
    let words: Vec<&str> = stem
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    (!words.is_empty()).then(|| words.join("-"))
}

pub fn desktop_name(slug: &str) -> String {
    format!("{PREFIX}{slug}.desktop")
}

pub fn rewrite(original: &str, image: &Path, icon: Option<&Path>) -> Option<String> {
    DesktopEntry::parse(original)?;
    let path = image.to_str().filter(|path| !path.contains(UNSAFE))?;
    let mut main = false;
    let mut lines = Vec::new();
    for line in original.lines() {
        if line.starts_with('[') {
            main = line.trim() == MAIN_GROUP;
            lines.push(line.to_owned());
            if main {
                lines.push(format!("TryExec={path}"));
            }
            continue;
        }
        if let Some(line) = rewritten(line, main, path, icon) {
            lines.push(line);
        }
    }
    Some(lines.join("\n") + "\n")
}

fn rewritten(line: &str, main: bool, path: &str, icon: Option<&Path>) -> Option<String> {
    let Some((key, value)) = line.split_once('=') else {
        return Some(line.to_owned());
    };
    match (key.trim(), main, icon) {
        ("TryExec", true, _) => None,
        ("Exec", _, _) => Some(format!(
            "Exec=\"{}\"{}",
            path.replace('%', "%%"),
            arguments(value)
        )),
        ("Icon", true, Some(icon)) => Some(format!("Icon={}", icon.display())),
        _ => Some(line.to_owned()),
    }
}

fn arguments(exec: &str) -> &str {
    let exec = exec.trim_start();
    let rest = match exec.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').map_or("", |(_, rest)| rest),
        None => exec.find(char::is_whitespace).map_or("", |at| &exec[at..]),
    };
    rest.trim_end()
}
