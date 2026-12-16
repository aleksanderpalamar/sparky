use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "sparky-settings-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-settings-symbolic.svg"),
    },
    Icon {
        name: "sparky-appearance-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-appearance-symbolic.svg"),
    },
    Icon {
        name: "sparky-applications-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-applications-symbolic.svg"),
    },
    Icon {
        name: "sparky-startup-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-startup-symbolic.svg"),
    },
    Icon {
        name: "sparky-region-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-region-symbolic.svg"),
    },
    Icon {
        name: "sparky-users-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-users-symbolic.svg"),
    },
    Icon {
        name: "sparky-themes-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-themes-symbolic.svg"),
    },
    Icon {
        name: "sparky-performance-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-performance-symbolic.svg"),
    },
    Icon {
        name: "sparky-dock-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-dock-symbolic.svg"),
    },
    Icon {
        name: "sparky-about-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-about-symbolic.svg"),
    },
    Icon {
        name: "sparky-check-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-check-symbolic.svg"),
    },
    Icon {
        name: "sparky-fold-open-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-fold-open-symbolic.svg"),
    },
    Icon {
        name: "sparky-fold-closed-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-fold-closed-symbolic.svg"),
    },
    Icon {
        name: "sparky-dot-symbolic",
        context: Context::Actions,
        template: include_str!("../../templates/actions/sparky-dot-symbolic.svg"),
    },
];
