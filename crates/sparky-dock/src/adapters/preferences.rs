use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

use iced::futures::channel::mpsc::{UnboundedSender, unbounded};
use iced::futures::{SinkExt, Stream, StreamExt};
use sparky_config::{Config, Dock};

const INTERVAL: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Watched {
    Dock(Dock),
    Launcher(String),
}

pub fn changes() -> impl Stream<Item = Watched> {
    iced::stream::channel(4, async |mut output| {
        let (sender, mut found) = unbounded();
        thread::spawn(move || follow(&sender));
        while let Some(watched) = found.next().await {
            if output.send(watched).await.is_err() {
                return;
            }
        }
    })
}

pub fn read(path: &Path) -> Result<Config, String> {
    match fs::read_to_string(path) {
        Ok(text) => sparky_config::parse(&text).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(error.to_string()),
    }
}

fn follow(sender: &UnboundedSender<Watched>) {
    let path = location();
    let mut seen: Option<Option<SystemTime>> = None;
    while !sender.is_closed() {
        let stamp = fs::metadata(&path).and_then(|meta| meta.modified()).ok();
        if seen != Some(stamp) {
            seen = Some(stamp);
            let delivered = match read(&path) {
                Ok(config) => announce(sender, config),
                Err(error) => {
                    eprintln!("sparky-dock: {}: {error}", path.display());
                    true
                }
            };
            if !delivered {
                return;
            }
        }
        thread::sleep(INTERVAL);
    }
}

pub fn watched(config: Config) -> [Watched; 2] {
    [
        Watched::Dock(config.dock),
        Watched::Launcher(config.apps.launcher),
    ]
}

fn announce(sender: &UnboundedSender<Watched>, config: Config) -> bool {
    watched(config)
        .into_iter()
        .all(|item| sender.unbounded_send(item).is_ok())
}

fn location() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    sparky_config::path(std::env::var("XDG_CONFIG_HOME").ok().as_deref(), &home)
}
