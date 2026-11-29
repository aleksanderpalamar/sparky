use std::path::PathBuf;

use crate::app::state::Files;
use crate::domain::clip_content::{Content, ContentKind};
use crate::domain::naming::free_name;
use crate::domain::undo::Record;
use crate::i18n;

impl Files {
    pub fn copy_path(&mut self) {
        let mut paths = self.chosen_paths();
        if paths.is_empty() {
            paths.push(self.location.clone());
        }
        self.publish_paths(&paths);
    }

    pub fn copy_path_of(&mut self, path: PathBuf) {
        self.publish_paths(&[path]);
    }

    fn publish_paths(&mut self, paths: &[PathBuf]) {
        let text = paths
            .iter()
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        match self.services.clipboard.publish_text(&text) {
            Ok(()) => self.inform(i18n::counted("path-copied", paths.len())),
            Err(error) => self.fail(i18n::with(
                "clipboard-not-published",
                "error",
                error.to_string(),
            )),
        }
    }

    pub(super) fn paste_content(&mut self, content: Content) {
        let base = i18n::text(match content.kind {
            ContentKind::Image => "pasted-image",
            ContentKind::Video => "pasted-video",
            ContentKind::Text => "pasted-text",
        });
        let wanted = format!("{base}.{}", content.extension);
        let location = self.location.clone();
        let disk = self.services.disk.as_ref();
        let name = free_name(&wanted, |candidate| disk.exists(&location.join(candidate)));
        let bytes = match content.kind {
            ContentKind::Text => String::from_utf8_lossy(&content.bytes)
                .into_owned()
                .into_bytes(),
            ContentKind::Image | ContentKind::Video => content.bytes,
        };
        let target = location.join(&name);
        if let Err(error) = disk.write_new(&target, &bytes) {
            self.fail(format!("{name}: {error}"));
            return;
        }
        self.refresh();
        self.listing.select_name(&name);
        self.journal.push(Record::Created(target));
        self.inform(i18n::with("pasted-as", "name", name));
    }
}
