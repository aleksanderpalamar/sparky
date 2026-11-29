use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use iced::Task;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::properties::{Contents, Properties};

static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct Measure {
    pub request: u64,
    pub cancel: Arc<AtomicBool>,
}

impl Files {
    pub fn show_properties(&mut self) -> Task<Message> {
        let chosen = self.chosen_paths();
        match chosen.as_slice() {
            [] => self.properties_of(self.location.clone()),
            [only] => self.properties_of(only.clone()),
            _ => {
                self.stop_measure();
                let mut details = Properties::selection(self.location.clone(), chosen.len());
                details.modes = self.read_modes(&chosen);
                self.details = Some(details);
                self.start_measure(chosen)
            }
        }
    }

    pub fn properties_of(&mut self, path: PathBuf) -> Task<Message> {
        self.stop_measure();
        match self.services.disk.properties(&path) {
            Ok(mut details) => {
                let counting = details.contents == Contents::Counting;
                details.modes = self.read_modes(std::slice::from_ref(&path));
                self.details = Some(details);
                match counting {
                    true => self.start_measure(vec![path]),
                    false => Task::none(),
                }
            }
            Err(error) => {
                self.fail(error);
                Task::none()
            }
        }
    }

    pub fn measured(&mut self, request: u64, contents: Contents) {
        if self
            .measure
            .as_ref()
            .is_none_or(|measure| measure.request != request)
        {
            return;
        }
        self.measure = None;
        if let Some(details) = self.details.as_mut() {
            details.contents = contents;
        }
    }

    pub fn stop_measure(&mut self) {
        self.stop_hashing();
        if let Some(measure) = self.measure.take() {
            measure.cancel.store(true, Ordering::SeqCst);
        }
    }

    fn start_measure(&mut self, roots: Vec<PathBuf>) -> Task<Message> {
        let request = NEXT.fetch_add(1, Ordering::SeqCst);
        let cancel = Arc::new(AtomicBool::new(false));
        self.measure = Some(Measure {
            request,
            cancel: cancel.clone(),
        });
        let measurer = self.services.measurer.clone();
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || measurer.measure(&roots, &cancel))
                    .await
                    .unwrap_or(Contents::Counting)
            },
            move |contents| Message::Measured(request, contents),
        )
    }
}
