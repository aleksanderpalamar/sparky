use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::app::search::Search;
use crate::app::state::{Files, Mode};
use crate::domain::listing::Hidden;
use crate::domain::search::{Finish, Query, Scope};
use crate::domain::sidebar_location::SidebarLocation;

impl Files {
    pub(super) fn search_scope(&self) -> Option<Scope> {
        match self.sidebar_page {
            Some(SidebarLocation::Recent) => Some(Scope::Recent),
            Some(SidebarLocation::Favorites | SidebarLocation::Network) => None,
            None if self.in_trash() => Some(Scope::Trash),
            None => Some(Scope::Folder),
        }
    }

    pub(super) fn search_here(&mut self, query: Query, scope: Scope) {
        self.notice = None;
        self.mode = Mode::Browse;
        if !self.filter_scope(&query, scope) {
            return;
        }
        self.search = Some(Search {
            id: crate::app::search::next_id(),
            query: query.text().to_owned(),
            cancel: Arc::new(AtomicBool::new(false)),
            finish: Some(Finish::Complete),
            scope,
        });
    }

    pub(super) fn filter_scope(&mut self, query: &Query, scope: Scope) -> bool {
        match scope {
            Scope::Recent => self.filter_recent(query),
            Scope::Trash => self.filter_trash(query),
            Scope::Folder => true,
        }
    }

    fn filter_recent(&mut self, query: &Query) -> bool {
        let hidden = self.listing.hidden();
        match self.services.sidebar.list(SidebarLocation::Recent) {
            Ok(items) => {
                self.sidebar_items = items
                    .into_iter()
                    .filter(|item| hidden == Hidden::Shown || !item.name.starts_with('.'))
                    .filter(|item| query.matches(&item.name))
                    .collect();
                self.sidebar_cursor = 0;
                true
            }
            Err(error) => {
                self.fail(error);
                false
            }
        }
    }

    fn filter_trash(&mut self, query: &Query) -> bool {
        match self.listed(&self.location) {
            Ok(entries) => {
                let found = entries
                    .into_iter()
                    .filter(|entry| query.matches(&entry.name))
                    .collect();
                self.listing.replace(found);
                self.listing.ensure_selection();
                self.fill_visible();
                true
            }
            Err(error) => {
                self.fail(format!("{}: {error}", self.shown(&self.location)));
                false
            }
        }
    }
}
