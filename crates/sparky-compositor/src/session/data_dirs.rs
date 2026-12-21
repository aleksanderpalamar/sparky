use std::env;

const DEFAULT: &str = "/usr/local/share:/usr/share";
const SYSTEM_EXPORTS: &str = "/var/lib/flatpak/exports/share";
const VARIABLE: &str = "XDG_DATA_DIRS";

pub fn session_data_dirs() -> String {
    let current = env::var(VARIABLE).ok();
    let data_home = env::var("XDG_DATA_HOME")
        .ok()
        .filter(|path| path.starts_with('/'))
        .unwrap_or_else(|| format!("{}/.local/share", env::var("HOME").unwrap_or_default()));
    with_flatpak(current.as_deref(), &data_home)
}

pub fn with_flatpak(current: Option<&str>, data_home: &str) -> String {
    let base = current.filter(|value| !value.is_empty()).unwrap_or(DEFAULT);
    let present: Vec<&str> = base.split(':').map(trimmed).collect();
    let user = format!("{data_home}/flatpak/exports/share");
    let missing: Vec<&str> = [user.as_str(), SYSTEM_EXPORTS]
        .into_iter()
        .filter(|folder| !present.contains(&trimmed(folder)))
        .collect();
    missing
        .into_iter()
        .chain(std::iter::once(base))
        .collect::<Vec<_>>()
        .join(":")
}

fn trimmed(folder: &str) -> &str {
    folder.trim_end_matches('/')
}
