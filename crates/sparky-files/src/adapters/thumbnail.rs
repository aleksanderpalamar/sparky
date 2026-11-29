use std::fs;
use std::path::Path;

use image::{ImageReader, Limits};

use crate::domain::gallery::PICTURE_SIZE;
use crate::domain::thumbnail::{Thumbnail, supported};
use crate::ports::{PictureSource, ThumbnailSource};

pub struct FileThumbnail;

impl ThumbnailSource for FileThumbnail {
    fn load(&self, path: &Path) -> Option<Thumbnail> {
        decode(path, 128)
    }
}

impl PictureSource for FileThumbnail {
    fn picture(&self, path: &Path) -> Option<Thumbnail> {
        decode(path, PICTURE_SIZE)
    }
}

fn decode(path: &Path, size: u32) -> Option<Thumbnail> {
    if !supported(path) {
        return None;
    }
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() || metadata.len() > 16 * 1024 * 1024 {
        return None;
    }
    let mut reader = ImageReader::open(path).ok()?.with_guessed_format().ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let decoded = reader.decode().ok()?;
    let fitted = match decoded.width() > size || decoded.height() > size {
        true => decoded.thumbnail(size, size),
        false => decoded,
    };
    let image = fitted.to_rgba8();
    Some(Thumbnail {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    })
}

#[cfg(test)]
mod tests {
    use super::{FileThumbnail, PictureSource, ThumbnailSource, fs};
    use image::{ImageBuffer, Rgb};
    use std::process::Command;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn decodifica_miniatura_limitada_e_ignora_arquivo_corrompido() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("imagem.png");
        ImageBuffer::from_pixel(512, 256, Rgb([10u8, 20, 30]))
            .save(&path)
            .unwrap();
        let preview = FileThumbnail.load(&path).unwrap();
        assert_eq!((preview.width, preview.height), (128, 64));
        assert_eq!(preview.rgba.len(), 128 * 64 * 4);
        fs::write(&path, b"quebrado").unwrap();
        assert!(FileThumbnail.load(&path).is_none());
    }

    #[test]
    fn imagem_da_galeria_cabe_em_2048_sem_ampliar_as_pequenas() {
        let dir = tempfile::tempdir().unwrap();
        let grande = dir.path().join("grande.png");
        ImageBuffer::from_pixel(4096, 1024, Rgb([1u8, 2, 3]))
            .save(&grande)
            .unwrap();
        let foto = FileThumbnail.picture(&grande).unwrap();
        assert_eq!((foto.width, foto.height), (2048, 512));
        let pequena = dir.path().join("pequena.png");
        ImageBuffer::from_pixel(300, 200, Rgb([1u8, 2, 3]))
            .save(&pequena)
            .unwrap();
        let foto = FileThumbnail.picture(&pequena).unwrap();
        assert_eq!((foto.width, foto.height), (300, 200));
    }

    #[test]
    fn fifo_com_extensao_de_imagem_nao_bloqueia_previa() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preview.png");
        assert!(
            Command::new("mkfifo")
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(FileThumbnail.load(&path));
        });
        assert!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .is_none()
        );
    }
}
