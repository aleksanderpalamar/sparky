use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use sparky_xdg::icons::{IconTheme, configured_theme, icon_roots};

use crate::domain::indicator::icon_names;
use crate::domain::tray::TrayIcon;

const CHECK_EVERY: Duration = Duration::from_secs(1);

pub type Chooser = Box<dyn Fn() -> String + Send + Sync>;

struct Loaded {
    name: String,
    theme: IconTheme,
    checked: Instant,
}

pub struct Icons {
    roots: Vec<PathBuf>,
    pixmaps: Vec<PathBuf>,
    choose: Chooser,
    every: Duration,
    loaded: Mutex<Loaded>,
}

impl Icons {
    pub fn current() -> Self {
        Self::watching(icon_roots(), Box::new(configured_theme), CHECK_EVERY)
    }

    pub fn shared() -> &'static Icons {
        static ICONS: OnceLock<Icons> = OnceLock::new();
        ICONS.get_or_init(Icons::current)
    }

    pub fn new(roots: Vec<PathBuf>, preferred: &str) -> Self {
        let name = preferred.to_owned();
        Self::watching(roots, Box::new(move || name.clone()), Duration::MAX)
    }

    pub fn watching(roots: Vec<PathBuf>, choose: Chooser, every: Duration) -> Self {
        let pixmaps = roots
            .iter()
            .filter(|root| root.file_name().is_some_and(|name| name == "icons"))
            .filter_map(|root| root.parent().map(|parent| parent.join("pixmaps")))
            .collect();
        let name = choose();
        let loaded = Loaded {
            theme: IconTheme::new(roots.clone(), &name),
            name,
            checked: Instant::now(),
        };
        Self {
            roots,
            pixmaps,
            choose,
            every,
            loaded: Mutex::new(loaded),
        }
    }

    pub fn theme_name(&self) -> String {
        self.loaded().name.clone()
    }

    pub fn refreshed(&self, icon: &TrayIcon) -> TrayIcon {
        let (TrayIcon::File(path) | TrayIcon::Symbolic(path)) = icon else {
            return icon.clone();
        };
        if !self.roots.iter().any(|root| path.starts_with(root)) {
            return icon.clone();
        }
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| self.resolve(stem, None))
            .unwrap_or_else(|| icon.clone())
    }

    fn lookup(&self, names: &[&str]) -> Option<PathBuf> {
        self.loaded().theme.resolve(names)
    }

    fn loaded(&self) -> MutexGuard<'_, Loaded> {
        let mut loaded = self
            .loaded
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if loaded.checked.elapsed() >= self.every {
            loaded.checked = Instant::now();
            let name = (self.choose)();
            if name != loaded.name {
                loaded.theme = IconTheme::new(self.roots.clone(), &name);
                loaded.name = name;
            }
        }
        loaded
    }

    pub fn resolve(&self, name: &str, directory: Option<&str>) -> Option<TrayIcon> {
        if Path::new(name).is_absolute() {
            return Path::new(name).is_file().then(|| icon(PathBuf::from(name)));
        }
        let key = name
            .strip_suffix(".svg")
            .or_else(|| name.strip_suffix(".png"))
            .unwrap_or(name);
        let names = icon_names(key);
        let symbolic: Vec<_> = names
            .iter()
            .filter(|name| name.ends_with("-symbolic"))
            .map(String::as_str)
            .collect();
        if let Some(path) = self.lookup(&symbolic) {
            return Some(icon(path));
        }
        if let Some(path) = directory.and_then(|directory| custom(Path::new(directory), name)) {
            return Some(icon(path));
        }
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        self.lookup(&names)
            .or_else(|| {
                self.pixmaps
                    .iter()
                    .find_map(|directory| custom(directory, name))
            })
            .map(icon)
    }
}

fn custom(directory: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || Path::new(name).components().count() != 1 || name == "." || name == ".." {
        return None;
    }
    [
        name.to_owned(),
        format!("{name}.svg"),
        format!("{name}.png"),
    ]
    .iter()
    .map(|name| directory.join(name))
    .find(|path| path.is_file())
}

fn icon(path: PathBuf) -> TrayIcon {
    let symbolic = path.extension().is_some_and(|extension| extension == "svg")
        && path.file_stem().is_some_and(|name| {
            let name = name.to_string_lossy();
            name.ends_with("-symbolic") || name.ends_with("_mono")
        });
    match symbolic {
        true => TrayIcon::Symbolic(path),
        false => TrayIcon::File(path),
    }
}

#[cfg(test)]
#[path = "icons_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "icons_theme_tests.rs"]
mod theme_tests;
