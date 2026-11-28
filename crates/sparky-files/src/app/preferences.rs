use iced::Task;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::preferences::{Click, Preference, Preferences};
use crate::ports::PreferenceStore;

impl Files {
    pub fn preferences(&self) -> Preferences {
        Preferences {
            folders: self.folders,
            click: self.click,
            zooms: self.zooms,
            typing: self.typing,
            recents: self.recents,
        }
    }

    pub fn adopt_store(&mut self, store: Box<dyn PreferenceStore>) {
        self.services.preferences = store;
        self.apply_preferences();
    }

    pub(super) fn apply_preferences(&mut self) {
        match self.services.preferences.load() {
            Ok(preferences) => {
                self.folders = preferences.folders;
                self.click = preferences.click;
                self.zooms = preferences.zooms;
                self.typing = preferences.typing;
                self.recents = preferences.recents;
                self.align_folders();
            }
            Err(error) => self.fail(error),
        }
    }

    pub fn toggle(&mut self, preference: Preference) {
        let next = self.preferences().toggled(preference);
        self.folders = next.folders;
        self.click = next.click;
        self.recents = next.recents;
        self.align_folders();
        self.save_preferences();
    }

    pub(super) fn save_preferences(&mut self) {
        if let Err(error) = self.services.preferences.save(&self.preferences()) {
            self.fail(error);
        }
    }

    pub(super) fn align_folders(&mut self) {
        let order = self.listing.order();
        if order.folders != self.folders {
            self.listing.set_order(order.with_folders(self.folders));
        }
    }

    pub(super) fn single_click(&self, index: usize) -> Task<Message> {
        match self.click {
            Click::Single => Task::done(Message::Activated(index)),
            Click::Double => Task::none(),
        }
    }
}
