use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "sparky-files",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-files.svg"),
    },
    Icon {
        name: "sparky-image",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-image.svg"),
    },
    Icon {
        name: "sparky-launcher",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-launcher.svg"),
    },
    Icon {
        name: "sparky-monitor",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-monitor.svg"),
    },
    Icon {
        name: "sparky-notifications",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-notifications.svg"),
    },
    Icon {
        name: "sparky-settings",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-settings.svg"),
    },
    Icon {
        name: "sparky-shot",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-shot.svg"),
    },
    Icon {
        name: "sparky-store",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-store.svg"),
    },
    Icon {
        name: "sparky-terminal",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky-terminal.svg"),
    },
    Icon {
        name: "sparky",
        context: Context::Apps,
        template: include_str!("../../templates/apps/sparky.svg"),
    },
];
