use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "folder-documents",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-documents.svg"),
    },
    Icon {
        name: "folder-download",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-download.svg"),
    },
    Icon {
        name: "folder-music",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-music.svg"),
    },
    Icon {
        name: "folder-pictures",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-pictures.svg"),
    },
    Icon {
        name: "folder-projects",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-projects.svg"),
    },
    Icon {
        name: "folder-publicshare",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-publicshare.svg"),
    },
    Icon {
        name: "folder-remote",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-remote.svg"),
    },
    Icon {
        name: "folder-templates",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-templates.svg"),
    },
    Icon {
        name: "folder-videos",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-videos.svg"),
    },
    Icon {
        name: "folder",
        context: Context::Places,
        template: include_str!("../../templates/places/folder.svg"),
    },
    Icon {
        name: "user-desktop",
        context: Context::Places,
        template: include_str!("../../templates/places/user-desktop.svg"),
    },
    Icon {
        name: "user-home",
        context: Context::Places,
        template: include_str!("../../templates/places/user-home.svg"),
    },
];
