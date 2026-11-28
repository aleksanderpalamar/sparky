use std::path::PathBuf;

use iced::Task;

use crate::app::jobs::Origin;
use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::clip::{Clip, ClipOffer, Pasted};
use crate::domain::clip_content::Content;
use crate::domain::image::ImageMime;
use crate::i18n;

pub(super) enum Paste {
    Files(Clip),
    Content(Content),
    Nothing,
}

impl Files {
    pub fn paste(&mut self) -> Task<Message> {
        match self.read_paste() {
            Paste::Files(clip) => {
                let into = self.location.clone();
                self.transfer_from(clip.clone(), into, Origin::Pasted(clip))
            }
            Paste::Content(content) => {
                self.paste_content(content);
                Task::none()
            }
            Paste::Nothing => {
                self.inform(i18n::text("nothing-to-paste"));
                Task::none()
            }
        }
    }

    pub fn publish_clip(&mut self) {
        let Some(clip) = self.clip.clone() else {
            return;
        };
        let image = match &clip {
            Clip::Copy(paths) => single_image(paths),
            Clip::Cut(_) => None,
        };
        let offer = ClipOffer {
            clip,
            image: image.clone(),
        };
        match self.services.clipboard.publish(&offer) {
            Ok(()) if image.is_some() => self.inform(i18n::text("image-copied")),
            Ok(()) => {}
            Err(error) => self.fail(i18n::with(
                "clipboard-not-published",
                "error",
                error.to_string(),
            )),
        }
    }

    pub fn clipboard_clip(&mut self) -> Option<Clip> {
        match self.read_paste() {
            Paste::Files(clip) => Some(clip),
            Paste::Content(_) | Paste::Nothing => None,
        }
    }

    pub(super) fn read_paste(&mut self) -> Paste {
        match self.services.clipboard.read() {
            Pasted::Files(clip) => {
                self.clip = Some(clip.clone());
                Paste::Files(clip)
            }
            Pasted::Content(content) => {
                self.clip = None;
                Paste::Content(content)
            }
            Pasted::Other => {
                self.clip = None;
                Paste::Nothing
            }
            Pasted::Unavailable => self.clip.clone().map_or(Paste::Nothing, Paste::Files),
        }
    }
}

fn single_image(paths: &[PathBuf]) -> Option<(PathBuf, ImageMime)> {
    let [path] = paths else {
        return None;
    };
    let mime = ImageMime::from_path(path)?;
    path.is_file().then(|| (path.clone(), mime))
}
