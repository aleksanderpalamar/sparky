use sparky_xdg::appimage_install::{data_home, integrate};
use sparky_xdg::applications::installed_located;
use sparky_xdg::desktop_entry::locale_from_env;
use sparky_xdg::origin::Mounted;

use crate::domain::app::App;

pub fn installed_apps() -> Vec<App> {
    let locale = locale_from_env();
    let mut apps: Vec<App> = installed_located()
        .iter()
        .filter_map(|(id, path, entry)| App::of(id, entry, &locale, &path.to_string_lossy()))
        .collect();
    apps.sort_by(|left, right| sparky_ui::natural::compare(&left.name, &right.name));
    apps
}

pub fn adopted_apps(found: &[Mounted]) -> Vec<App> {
    if let Some(data_home) = data_home() {
        for mounted in found {
            if let Err(error) = integrate(mounted, &data_home) {
                eprintln!(
                    "sparky-dock: não integrou {}: {error}",
                    mounted.image.display()
                );
            }
        }
    }
    installed_apps()
}
