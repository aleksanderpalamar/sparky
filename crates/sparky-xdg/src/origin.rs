use std::fs;
use std::path::{Path, PathBuf};

const IMAGE: &str = "APPIMAGE";
const MOUNT: &str = "APPDIR";
const FLATPAK_SCOPE: &str = "app-flatpak-";
const SCOPE: &str = ".scope";

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Origin {
    #[default]
    Native,
    AppImage(Mounted),
    Flatpak(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mounted {
    pub image: PathBuf,
    pub mount: Option<PathBuf>,
}

pub fn of_process(pid: u32) -> Origin {
    let process = Path::new("/proc").join(pid.to_string());
    let environ = fs::read(process.join("environ")).unwrap_or_default();
    let cgroup = fs::read_to_string(process.join("cgroup")).unwrap_or_default();
    read(&environ, &cgroup)
}

pub fn read(environ: &[u8], cgroup: &str) -> Origin {
    if let Some(id) = flatpak(cgroup) {
        return Origin::Flatpak(id);
    }
    appimage(environ).map_or(Origin::Native, Origin::AppImage)
}

fn flatpak(cgroup: &str) -> Option<String> {
    cgroup
        .lines()
        .flat_map(|line| line.split('/'))
        .find_map(flatpak_scope)
}

fn flatpak_scope(segment: &str) -> Option<String> {
    let named = segment.strip_prefix(FLATPAK_SCOPE)?.strip_suffix(SCOPE)?;
    let (id, instance) = named.rsplit_once('-')?;
    let numbered = !instance.is_empty() && instance.bytes().all(|byte| byte.is_ascii_digit());
    (numbered && !id.is_empty()).then(|| id.to_owned())
}

fn appimage(environ: &[u8]) -> Option<Mounted> {
    let image = PathBuf::from(variable(environ, IMAGE)?);
    if !image.is_absolute() {
        return None;
    }
    let mount = variable(environ, MOUNT).map(PathBuf::from);
    Some(Mounted { image, mount })
}

fn variable<'a>(environ: &'a [u8], name: &str) -> Option<&'a str> {
    environ
        .split(|byte| *byte == 0)
        .filter_map(|entry| std::str::from_utf8(entry).ok())
        .find_map(|entry| entry.strip_prefix(name)?.strip_prefix('='))
        .filter(|value| !value.is_empty())
}
