use std::path::{Path, PathBuf};

use iced::Task;
use sparky_ui::viewport::Viewport;

use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::domain::application::Opening;
use crate::domain::archive;
use crate::domain::entry::Kind;
use crate::domain::listing::Listing;

impl Files {
    pub fn go(&mut self, path: PathBuf) -> bool {
        let left = self.here();
        let moved = self.enter(path);
        if moved {
            self.remember(left);
        }
        moved
    }

    pub(super) fn enter(&mut self, path: PathBuf) -> bool {
        let order = self.order_for(&path);
        match self.listed_in(&path, order) {
            Ok(entries) => {
                self.stop_search();
                let hidden = self.listing.hidden();
                self.listing = Listing::arranged(entries, hidden, order);
                self.viewport = Viewport::new(self.viewport.rows());
                self.stamp = self.services.disk.stamp(&path);
                self.location = path;
                self.sidebar_page = None;
                self.network_uri = None;
                self.network_pending = None;
                self.sidebar_items.clear();
                self.mode = Mode::Browse;
                self.fill_visible();
                true
            }
            Err(error) => {
                self.fail(format!("{}: {error}", self.shown(&path)));
                false
            }
        }
    }

    pub fn open_selected(&mut self) -> Task<Message> {
        if self.sidebar_page.is_some() {
            return Task::none();
        }
        if self.in_trash() {
            self.inform("Restaure o item para abri-lo".to_owned());
            return Task::none();
        }
        let Some(entry) = self.listing.selected() else {
            return Task::none();
        };
        let path = self.location.join(&entry.name);
        if !self.services.disk.exists(&path) {
            let name = entry.name.clone();
            self.fail(crate::i18n::with("item-gone", "name", name));
            self.refresh();
            return Task::none();
        }
        match (entry.kind, archive::extractable(&entry.name)) {
            (Kind::Directory, _) => {
                self.go(path);
            }
            (Kind::File, Some(_)) => return self.ask_extract_destination(vec![path]),
            (Kind::File, None) => return self.launch(path),
        }
        Task::none()
    }

    pub fn parent(&mut self) {
        if self.search.is_some() {
            self.end_search();
            return;
        }
        if self.sidebar_page.is_some() {
            self.home();
            return;
        }
        if self.in_trash() {
            self.home();
            return;
        }
        let Some(parent) = self.location.parent().map(Path::to_path_buf) else {
            return;
        };
        let child = self
            .location
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        if self.go(parent)
            && let Some(child) = child
        {
            self.listing.select_name(&child);
        }
    }

    pub fn home(&mut self) {
        self.go(self.home.clone());
    }

    pub fn place(&mut self, index: usize) {
        if let Some(place) = self.places.get(index) {
            self.go(place.path.clone());
        }
    }

    pub fn refresh(&mut self) {
        if self.network_uri.is_some() {
            return;
        }
        if self.search.is_some() {
            self.prune_search();
            return;
        }
        if let Some(page) = self.sidebar_page {
            self.open_sidebar(page);
            return;
        }
        match self.listed(&self.location) {
            Ok(entries) => {
                self.listing.replace(entries);
                self.stamp = self.services.disk.stamp(&self.location);
                self.fill_visible();
            }
            Err(error) => self.fail(format!("{}: {error}", self.shown(&self.location))),
        }
        self.follow();
    }

    pub fn refresh_if_changed(&mut self) {
        if self.sidebar_page.is_some() || self.search.is_some() {
            return;
        }
        if self.services.disk.stamp(&self.location) != self.stamp {
            self.refresh();
        }
    }

    pub(super) fn launch(&mut self, path: PathBuf) -> Task<Message> {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        match self.services.opener.open(&path) {
            Ok(Opening::NoApplication) => return self.begin_open_with(path),
            Ok(Opening::Started) => self.inform(format!("Abrindo {name}")),
            Err(error) => self.fail(format!("{name}: {error}")),
        }
        Task::none()
    }
}
