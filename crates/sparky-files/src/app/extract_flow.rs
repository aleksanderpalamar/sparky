use iced::Task;
use sparky_ui::prompt;

use crate::app::extraction::Locked;
use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::domain::archive::Unpack;
use crate::domain::destination;
use crate::domain::entry::Kind;
use crate::i18n;

impl Files {
    pub fn begin_extract_to(&mut self) -> Task<Message> {
        let archives = self.archives();
        if archives.is_empty() {
            return Task::none();
        }
        self.input = self.location.display().to_string();
        self.mode = Mode::ExtractTo(archives);
        prompt::focus()
    }

    pub(super) fn finish_extract_to(
        &mut self,
        archives: Vec<std::path::PathBuf>,
        input: &str,
    ) -> Task<Message> {
        let Some(into) = destination::resolve(input, &self.location, &self.home) else {
            self.fail(i18n::text("need-destination"));
            return Task::none();
        };
        self.extract_into(archives, into)
    }

    pub(super) fn extract_into(
        &mut self,
        archives: Vec<std::path::PathBuf>,
        into: std::path::PathBuf,
    ) -> Task<Message> {
        match self.services.disk.properties(&into) {
            Ok(details) if details.kind == Kind::Directory => {}
            Ok(_) => {
                self.fail(i18n::text("destination-not-folder"));
                return Task::none();
            }
            Err(error) => {
                self.fail(format!("{}: {error}", self.shown(&into)));
                return Task::none();
            }
        }
        let unpacks = archives
            .into_iter()
            .map(|archive| Unpack {
                archive,
                into: into.clone(),
                passphrase: None,
            })
            .collect();
        self.run_extract(unpacks)
    }

    pub(super) fn ask_passphrase(&mut self, locked: Locked) {
        let name = locked
            .unpack
            .archive
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let key = match locked.unpack.passphrase.is_some() {
            true => "passphrase-wrong",
            false => "passphrase-needed",
        };
        self.fail(i18n::with(key, "name", name));
        self.input.clear();
        self.mode = Mode::Passphrase(locked);
    }

    pub(super) fn finish_passphrase(&mut self, locked: Locked, input: String) -> Task<Message> {
        let mut unpacks = vec![Unpack {
            passphrase: Some(input),
            ..locked.unpack
        }];
        unpacks.extend(locked.rest);
        self.run_extract(unpacks)
    }
}
