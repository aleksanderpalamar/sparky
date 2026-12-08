use super::{Context, Icon};

pub const ICONS: &[Icon] = &[
    Icon {
        name: "application-pdf",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/application-pdf.svg"),
    },
    Icon {
        name: "application-x-archive",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/application-x-archive.svg"),
    },
    Icon {
        name: "application-x-cd-image",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/application-x-cd-image.svg"),
    },
    Icon {
        name: "application-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/application-x-generic.svg"),
    },
    Icon {
        name: "application-x-shellscript",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/application-x-shellscript.svg"),
    },
    Icon {
        name: "audio-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/audio-x-generic.svg"),
    },
    Icon {
        name: "image-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/image-x-generic.svg"),
    },
    Icon {
        name: "package-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/package-x-generic.svg"),
    },
    Icon {
        name: "text-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/text-x-generic.svg"),
    },
    Icon {
        name: "text-x-script",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/text-x-script.svg"),
    },
    Icon {
        name: "video-x-generic",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/video-x-generic.svg"),
    },
    Icon {
        name: "x-office-document",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/x-office-document.svg"),
    },
    Icon {
        name: "x-office-presentation",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/x-office-presentation.svg"),
    },
    Icon {
        name: "x-office-spreadsheet",
        context: Context::MimeTypes,
        template: include_str!("../../templates/mimetypes/x-office-spreadsheet.svg"),
    },
];
