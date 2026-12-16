use std::cmp::Reverse;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;
use walkdir::WalkDir;

use crate::domain::agent_engine::Engine;

const CHUNK: u64 = 256 * 1024;
const SEARCHED: u64 = 16 * 1024 * 1024;
const FILES: usize = 20;

#[derive(Clone, Copy)]
pub struct Source {
    needle: &'static str,
    parse: fn(&Value) -> Option<Engine>,
}

pub const CLAUDE: Source = Source {
    needle: "\"assistant\"",
    parse: claude,
};

pub const CODEX: Source = Source {
    needle: "\"turn_context\"",
    parse: codex,
};

pub fn latest(root: &Path, source: Source) -> Option<Engine> {
    recent(root)
        .iter()
        .find_map(|path| last_in(path, source).ok().flatten())
}

fn recent(root: &Path) -> Vec<PathBuf> {
    let mut files: Vec<_> = WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
        .filter_map(|entry| {
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, entry.into_path()))
        })
        .collect();
    files.sort_by_key(|(modified, _)| Reverse(*modified));
    files
        .into_iter()
        .take(FILES)
        .map(|(_, path)| path)
        .collect()
}

fn last_in(path: &Path, source: Source) -> io::Result<Option<Engine>> {
    let mut file = File::open(path)?;
    let mut start = file.metadata()?.len();
    let floor = start.saturating_sub(SEARCHED);
    let mut pending = Vec::new();
    while start > floor {
        let from = start.saturating_sub(CHUNK).max(floor);
        let mut bytes = vec![0; usize::try_from(start - from).map_err(io::Error::other)?];
        file.seek(SeekFrom::Start(from))?;
        file.read_exact(&mut bytes)?;
        bytes.append(&mut pending);
        start = from;
        let complete = match start {
            0 => 0,
            _ => match bytes.iter().position(|byte| *byte == b'\n') {
                Some(end) => end + 1,
                None => {
                    pending = bytes;
                    continue;
                }
            },
        };
        if let Some(engine) = last_line(&bytes[complete..], source) {
            return Ok(Some(engine));
        }
        bytes.truncate(complete);
        pending = bytes;
    }
    Ok(None)
}

fn last_line(bytes: &[u8], source: Source) -> Option<Engine> {
    String::from_utf8_lossy(bytes)
        .lines()
        .rev()
        .filter(|line| line.contains(source.needle))
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find_map(|value| (source.parse)(&value))
}

fn claude(value: &Value) -> Option<Engine> {
    if value["type"] != "assistant" || value["isSidechain"] == true {
        return None;
    }
    let model = value["message"]["model"].as_str()?;
    (!model.starts_with('<')).then(|| engine(model, &value["effort"]))
}

fn codex(value: &Value) -> Option<Engine> {
    if value["type"] != "turn_context" {
        return None;
    }
    let payload = &value["payload"];
    Some(engine(payload["model"].as_str()?, &payload["effort"]))
}

fn engine(model: &str, effort: &Value) -> Engine {
    Engine {
        model: model.to_owned(),
        effort: effort.as_str().map(str::to_owned),
    }
}
