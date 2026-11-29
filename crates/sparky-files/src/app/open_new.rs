use std::path::PathBuf;

use sparky_ui::viewport::Viewport;

use crate::app::state::Files;
use crate::app::tabs::Tab;
use crate::domain::entry::Entry;
use crate::domain::history::History;
use crate::domain::listing::Listing;
use crate::i18n;

impl Files {
    pub fn open_in_new_tabs(&mut self) {
        let tabs = self
            .chosen_folders()
            .into_iter()
            .map(|folder| self.fresh_tab(folder))
            .collect();
        self.tabs.insert_behind(tabs);
    }

    pub fn open_in_new_windows(&mut self) {
        for folder in self.chosen_folders() {
            if let Err(error) = self.services.opener.new_window(&folder) {
                self.fail(format!("{}: {error}", self.shown(&folder)));
            }
        }
    }

    pub fn open_terminal(&mut self, folder: PathBuf) {
        if let Err(error) = self.services.opener.open_terminal(&folder) {
            self.fail(i18n::with("terminal-failed", "error", error.to_string()));
        }
    }

    fn chosen_folders(&self) -> Vec<PathBuf> {
        self.listing
            .chosen()
            .iter()
            .filter(|name| self.listing.find(name).is_some_and(Entry::is_directory))
            .map(|name| self.location.join(name))
            .collect()
    }

    fn fresh_tab(&self, location: PathBuf) -> Tab {
        let order = self.order_for(&location);
        Tab {
            location,
            listing: Listing::arranged(Vec::new(), self.listing.hidden(), order),
            viewport: Viewport::new(self.viewport.rows()),
            stamp: None,
            sidebar_page: None,
            network_uri: None,
            network_pending: None,
            sidebar_items: Vec::new(),
            sidebar_cursor: 0,
            search: None,
            history: History::default(),
        }
    }
}
