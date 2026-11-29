use iced::Task;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::preferences::{Change, Click, Preference, Preferences};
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
            Ok(preferences) => self.adopt(preferences),
            Err(error) => self.fail(error),
        }
    }

    fn adopt(&mut self, preferences: Preferences) {
        self.folders = preferences.folders;
        self.click = preferences.click;
        self.zooms = preferences.zooms;
        self.typing = preferences.typing;
        self.recents = preferences.recents;
        self.align_folders();
    }

    pub fn toggle(&mut self, preference: Preference) {
        let next = self.preferences().toggled(preference);
        self.folders = next.folders;
        self.click = next.click;
        self.recents = next.recents;
        self.align_folders();
        self.store_change(match preference {
            Preference::FoldersFirst => Change::Folders(next.folders),
            Preference::SingleClick => Change::Click(next.click),
            Preference::ShowRecents => Change::Recents(next.recents),
        });
    }

    pub(super) fn store_change(&mut self, change: Change) {
        match self.services.preferences.change(change) {
            Ok(preferences) => {
                self.adopt(preferences);
                self.resize(self.size);
            }
            Err(error) => self.fail(error),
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
