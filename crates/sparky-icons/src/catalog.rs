#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    Places,
    MimeTypes,
    Apps,
    Devices,
    Status,
}

impl Context {
    pub const ALL: [Context; 5] = [
        Context::Places,
        Context::MimeTypes,
        Context::Apps,
        Context::Devices,
        Context::Status,
    ];

    pub fn folder(self) -> &'static str {
        match self {
            Context::Places => "scalable/places",
            Context::MimeTypes => "scalable/mimetypes",
            Context::Apps => "scalable/apps",
            Context::Devices => "scalable/devices",
            Context::Status => "scalable/status",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Context::Places => "Places",
            Context::MimeTypes => "MimeTypes",
            Context::Apps => "Applications",
            Context::Devices => "Devices",
            Context::Status => "Status",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Icon {
    pub name: &'static str,
    pub context: Context,
    pub template: &'static str,
}

pub const ICONS: &[Icon] = &[];
