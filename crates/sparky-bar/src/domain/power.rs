use sparky_ipc::SessionAction;

use super::indicator::Role;

pub struct Choice {
    pub action: SessionAction,
    pub label: &'static str,
    pub icon: &'static str,
    pub glyph: &'static str,
}

pub const ICON: &str = "system-shutdown-symbolic";
pub const GLYPH: &str = "󰐥";

pub const CHOICES: [Choice; 5] = [
    Choice {
        action: SessionAction::Lock,
        label: "power-lock",
        icon: "system-lock-screen-symbolic",
        glyph: "󰌾",
    },
    Choice {
        action: SessionAction::Suspend,
        label: "power-suspend",
        icon: "system-suspend-symbolic",
        glyph: "󰒲",
    },
    Choice {
        action: SessionAction::Logout,
        label: "power-logout",
        icon: "system-log-out-symbolic",
        glyph: "󰍃",
    },
    Choice {
        action: SessionAction::Reboot,
        label: "power-reboot",
        icon: "system-reboot-symbolic",
        glyph: "󰜉",
    },
    Choice {
        action: SessionAction::Poweroff,
        label: "power-poweroff",
        icon: ICON,
        glyph: GLYPH,
    },
];

pub fn slot(roles: &[Role]) -> usize {
    roles
        .iter()
        .position(|role| *role == Role::Audio)
        .map_or(roles.len(), |audio| audio + 1)
}
