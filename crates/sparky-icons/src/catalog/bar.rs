use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "audio-volume-high-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/audio-volume-high-symbolic.svg"),
    },
    Icon {
        name: "audio-volume-medium-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/audio-volume-medium-symbolic.svg"),
    },
    Icon {
        name: "audio-volume-low-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/audio-volume-low-symbolic.svg"),
    },
    Icon {
        name: "audio-volume-muted-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/audio-volume-muted-symbolic.svg"),
    },
    Icon {
        name: "audio-input-microphone-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/audio-input-microphone-symbolic.svg"),
    },
    Icon {
        name: "audio-headphones-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/audio-headphones-symbolic.svg"),
    },
    Icon {
        name: "audio-speakers-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/audio-speakers-symbolic.svg"),
    },
    Icon {
        name: "bluetooth-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/bluetooth-symbolic.svg"),
    },
    Icon {
        name: "bluetooth-active-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/bluetooth-active-symbolic.svg"),
    },
    Icon {
        name: "bluetooth-disabled-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/bluetooth-disabled-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-connected-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-connected-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-acquiring-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-acquiring-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-signal-excellent-symbolic",
        context: Context::Status,
        template: include_str!(
            "../../templates/status/network-wireless-signal-excellent-symbolic.svg"
        ),
    },
    Icon {
        name: "network-wireless-signal-good-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-signal-good-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-signal-ok-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-signal-ok-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-signal-weak-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-signal-weak-symbolic.svg"),
    },
    Icon {
        name: "network-wireless-signal-none-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wireless-signal-none-symbolic.svg"),
    },
    Icon {
        name: "network-wired-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wired-symbolic.svg"),
    },
    Icon {
        name: "network-wired-no-route-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-wired-no-route-symbolic.svg"),
    },
    Icon {
        name: "network-offline-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-offline-symbolic.svg"),
    },
    Icon {
        name: "network-vpn-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/network-vpn-symbolic.svg"),
    },
    Icon {
        name: "battery-good-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/battery-good-symbolic.svg"),
    },
    Icon {
        name: "video-display-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/video-display-symbolic.svg"),
    },
    Icon {
        name: "computer-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/computer-symbolic.svg"),
    },
    Icon {
        name: "preferences-system-notifications-symbolic",
        context: Context::Status,
        template: include_str!(
            "../../templates/status/preferences-system-notifications-symbolic.svg"
        ),
    },
    Icon {
        name: "system-shutdown-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/system-shutdown-symbolic.svg"),
    },
    Icon {
        name: "input-gaming-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/input-gaming-symbolic.svg"),
    },
    Icon {
        name: "input-keyboard-symbolic",
        context: Context::Devices,
        template: include_str!("../../templates/devices/input-keyboard-symbolic.svg"),
    },
    Icon {
        name: "sparky-agents-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/sparky-agents-symbolic.svg"),
    },
    Icon {
        name: "notifications-disabled-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/notifications-disabled-symbolic.svg"),
    },
    Icon {
        name: "sparky-pomodoro-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/sparky-pomodoro-symbolic.svg"),
    },
    Icon {
        name: "sparky-terminal-symbolic",
        context: Context::Status,
        template: include_str!("../../templates/status/sparky-terminal-symbolic.svg"),
    },
];
