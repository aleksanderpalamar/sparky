use std::collections::HashSet;
use std::path::PathBuf;

use sparky_xdg::origin::{Mounted, Origin};

use super::app::App;
use super::presence::Seen;

pub fn strays(apps: &[App], windows: &[Seen], tried: &HashSet<PathBuf>) -> Vec<Mounted> {
    let mut found: Vec<Mounted> = Vec::new();
    for seen in windows {
        let Origin::AppImage(mounted) = &seen.origin else {
            continue;
        };
        let known = tried.contains(&mounted.image)
            || apps.iter().any(|app| app.runs(&mounted.image))
            || found.iter().any(|other| other.image == mounted.image);
        if !known {
            found.push(mounted.clone());
        }
    }
    found
}
