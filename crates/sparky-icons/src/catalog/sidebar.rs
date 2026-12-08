use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "document-open-recent-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/document-open-recent-symbolic.svg"),
    },
    Icon {
        name: "media-eject-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/media-eject-symbolic.svg"),
    },
    Icon {
        name: "drive-harddisk-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/drive-harddisk-symbolic.svg"),
    },
    Icon {
        name: "drive-removable-media-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/drive-removable-media-symbolic.svg"),
    },
    Icon {
        name: "phone-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/phone-symbolic.svg"),
    },
    Icon {
        name: "folder-documents-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-documents-symbolic.svg"),
    },
    Icon {
        name: "folder-download-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-download-symbolic.svg"),
    },
    Icon {
        name: "folder-music-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-music-symbolic.svg"),
    },
    Icon {
        name: "folder-pictures-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-pictures-symbolic.svg"),
    },
    Icon {
        name: "folder-remote-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-remote-symbolic.svg"),
    },
    Icon {
        name: "folder-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-symbolic.svg"),
    },
    Icon {
        name: "folder-videos-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/folder-videos-symbolic.svg"),
    },
    Icon {
        name: "network-workgroup-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/network-workgroup-symbolic.svg"),
    },
    Icon {
        name: "user-desktop-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/user-desktop-symbolic.svg"),
    },
    Icon {
        name: "user-home-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/user-home-symbolic.svg"),
    },
    Icon {
        name: "user-trash-symbolic",
        context: Context::Places,
        template: include_str!("../../templates/places/user-trash-symbolic.svg"),
    },
    Icon {
        name: "starred-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/starred-symbolic.svg"),
    },
];
