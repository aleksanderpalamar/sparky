mod apps;
mod bar;
mod files;
mod folders;
mod settings;
mod sidebar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Places,
    MimeTypes,
    Apps,
    Devices,
    Status,
    Actions,
}

impl Context {
    pub const ALL: [Context; 6] = [
        Context::Places,
        Context::MimeTypes,
        Context::Apps,
        Context::Devices,
        Context::Status,
        Context::Actions,
    ];

    pub fn folder(self) -> &'static str {
        match self {
            Context::Places => "scalable/places",
            Context::MimeTypes => "scalable/mimetypes",
            Context::Apps => "scalable/apps",
            Context::Devices => "scalable/devices",
            Context::Status => "scalable/status",
            Context::Actions => "scalable/actions",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Context::Places => "Places",
            Context::MimeTypes => "MimeTypes",
            Context::Apps => "Applications",
            Context::Devices => "Devices",
            Context::Status => "Status",
            Context::Actions => "Actions",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon {
    pub name: &'static str,
    pub context: Context,
    pub template: &'static str,
}

pub fn all() -> Vec<Icon> {
    [
        apps::ICONS,
        folders::ICONS,
        files::ICONS,
        sidebar::ICONS,
        bar::ICONS,
        settings::ICONS,
    ]
    .concat()
}
