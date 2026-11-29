use std::path::PathBuf;
use std::sync::Arc;

use iced::Task;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::choice::{Purpose, Request};
use crate::i18n;
use crate::ports::chooser::{Closer, Shown};

impl Files {
    pub(super) fn ask_extract_destination(&mut self, archives: Vec<PathBuf>) -> Task<Message> {
        let request = Request {
            purpose: Purpose::Open {
                multiple: false,
                directory: true,
            },
            title: i18n::text("extract-destination-title"),
            accept: Some(i18n::text("extract-destination-accept")),
            folder: Some(self.location.clone()),
            filters: Vec::new(),
            filter: None,
        };
        let dialogs = Arc::clone(&self.services.dialogs);
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || dialogs.show(&request, &Closer::default()))
                    .await
                    .unwrap_or(Shown::Failed)
            },
            move |shown| Message::ExtractDestination(archives.clone(), shown),
        )
    }

    pub fn extract_destination(&mut self, archives: Vec<PathBuf>, shown: Shown) -> Task<Message> {
        match shown {
            Shown::Chosen(outcome) => match outcome.paths.into_iter().next() {
                Some(into) => self.extract_into(archives, into),
                None => Task::none(),
            },
            Shown::Cancelled => Task::none(),
            Shown::Failed => {
                self.fail(i18n::text("extract-destination-failed"));
                Task::none()
            }
        }
    }
}
