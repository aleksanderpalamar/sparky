#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentKind {
    Image,
    Video,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Content {
    pub kind: ContentKind,
    pub extension: &'static str,
    pub bytes: Vec<u8>,
}

const IMAGES: [(&str, &str); 18] = [
    ("image/png", "png"),
    ("image/x-png", "png"),
    ("image/jpeg", "jpg"),
    ("image/pjpeg", "jpg"),
    ("image/gif", "gif"),
    ("image/bmp", "bmp"),
    ("image/x-bmp", "bmp"),
    ("image/x-ms-bmp", "bmp"),
    ("image/webp", "webp"),
    ("image/tiff", "tiff"),
    ("image/x-tiff", "tiff"),
    ("image/svg+xml", "svg"),
    ("image/x-icon", "ico"),
    ("image/vnd.microsoft.icon", "ico"),
    ("image/avif", "avif"),
    ("image/heic", "heic"),
    ("image/heif", "heif"),
    ("image/jxl", "jxl"),
];

const VIDEOS: [(&str, &str); 12] = [
    ("video/mp4", "mp4"),
    ("video/webm", "webm"),
    ("video/ogg", "ogv"),
    ("video/mpeg", "mpeg"),
    ("video/quicktime", "mov"),
    ("video/x-msvideo", "avi"),
    ("video/avi", "avi"),
    ("video/x-matroska", "mkv"),
    ("video/x-flv", "flv"),
    ("video/3gpp", "3gp"),
    ("video/3gpp2", "3g2"),
    ("video/x-ms-wmv", "wmv"),
];

const TEXTS: [(&str, &str); 5] = [
    ("text/plain;charset=utf-8", "txt"),
    ("UTF8_STRING", "txt"),
    ("text/plain", "txt"),
    ("STRING", "txt"),
    ("TEXT", "txt"),
];

pub fn pick(offered: &[&str]) -> Option<(&'static str, &'static str, ContentKind)> {
    let groups: [(&[(&'static str, &'static str)], ContentKind); 3] = [
        (&IMAGES, ContentKind::Image),
        (&VIDEOS, ContentKind::Video),
        (&TEXTS, ContentKind::Text),
    ];
    groups.into_iter().find_map(|(table, kind)| {
        table
            .iter()
            .find(|(mime, _)| offered.contains(mime))
            .map(|(mime, extension)| (*mime, *extension, kind))
    })
}

#[cfg(test)]
mod tests {
    use super::{ContentKind, pick};

    #[test]
    fn imagem_tem_prioridade_sobre_video_e_texto() {
        let tipos = ["text/plain", "video/mp4", "image/png"];
        assert_eq!(pick(&tipos), Some(("image/png", "png", ContentKind::Image)));
        assert_eq!(
            pick(&["text/plain", "video/webm"]),
            Some(("video/webm", "webm", ContentKind::Video))
        );
        assert_eq!(
            pick(&["UTF8_STRING"]),
            Some(("UTF8_STRING", "txt", ContentKind::Text))
        );
        assert_eq!(pick(&["application/x-desconhecido"]), None);
    }
}
