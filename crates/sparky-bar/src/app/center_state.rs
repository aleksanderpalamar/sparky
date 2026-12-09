use crate::domain::bell::{Bell, bell, newest};
use crate::domain::calendar::Calendar;
use sparky_notifications::{client::Client, domain::Snapshot};
use std::sync::Arc;

#[derive(Debug)]
pub struct CenterState {
    pub calendar: Calendar,
    pub client: Option<Arc<Client>>,
    pub snapshot: Snapshot,
    pub error: Option<String>,
    pub seen: u32,
}

impl Default for CenterState {
    fn default() -> Self {
        Self::new(chrono::Local::now().date_naive())
    }
}

impl CenterState {
    pub fn new(today: chrono::NaiveDate) -> Self {
        Self {
            calendar: Calendar::new(today),
            client: None,
            snapshot: Snapshot::default(),
            error: Some(crate::i18n::text("notifications-connecting")),
            seen: 0,
        }
    }

    pub fn bell(&self) -> Bell {
        bell(&self.snapshot, self.seen)
    }

    pub fn mark_seen(&mut self) {
        self.seen = self.seen.max(newest(&self.snapshot));
    }

    pub fn forget_seen(&mut self) {
        self.seen = 0;
    }
}
