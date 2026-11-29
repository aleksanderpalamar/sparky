use std::fmt::Display;
use std::path::{Path, PathBuf};

use sparky_ui::notice::Notice;

use crate::app::state::Files;

impl Files {
    pub fn shown(&self, path: &Path) -> String {
        sparky_xdg::tilde(path, &self.home)
    }

    pub fn chosen_paths(&self) -> Vec<PathBuf> {
        self.listing
            .chosen()
            .iter()
            .map(|name| self.location.join(name))
            .collect()
    }

    pub fn follow(&mut self) {
        self.viewport.follow(
            self.listing.cursor() / self.layout.columns,
            self.layout.row_count(self.listing.len()),
        );
    }

    pub fn inform(&mut self, text: String) {
        self.notice = Some(Notice::Info(text));
    }

    pub fn fail(&mut self, error: impl Display) {
        self.notice = Some(Notice::Error(error.to_string()));
    }
}
