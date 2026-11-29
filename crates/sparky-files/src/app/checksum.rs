use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use iced::Task;

use crate::app::message::Message;
use crate::app::properties::Measure;
use crate::app::state::Files;
use crate::domain::properties::Checksum;

static NEXT: AtomicU64 = AtomicU64::new(1);

impl Files {
    pub fn calculate_checksum(&mut self) -> Task<Message> {
        let Some(details) = self
            .details
            .as_mut()
            .filter(|details| details.checksum == Checksum::Available)
        else {
            return Task::none();
        };
        details.checksum = Checksum::Calculating;
        let path = details.path.clone();
        self.stop_hashing();
        let request = NEXT.fetch_add(1, Ordering::SeqCst);
        let cancel = Arc::new(AtomicBool::new(false));
        self.hashing = Some(Measure {
            request,
            cancel: cancel.clone(),
        });
        let hasher = self.services.hasher.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || hasher.sha256(&path, &cancel))
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result.map_err(|error| error.to_string()))
            },
            move |result| Message::Checksummed(request, result),
        )
    }

    pub fn checksummed(&mut self, request: u64, result: Result<String, String>) {
        if self
            .hashing
            .as_ref()
            .is_none_or(|work| work.request != request)
        {
            return;
        }
        self.hashing = None;
        if let Some(details) = self.details.as_mut() {
            details.checksum = match result {
                Ok(sum) => Checksum::Done(sum),
                Err(error) => Checksum::Failed(error),
            };
        }
    }

    pub(super) fn stop_hashing(&mut self) {
        if let Some(work) = self.hashing.take() {
            work.cancel.store(true, Ordering::SeqCst);
        }
    }
}
