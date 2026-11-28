use std::path::Path;

use crate::app::state::Files;
use crate::domain::order::Order;
use crate::ports::SortStore;

impl Files {
    pub fn order_for(&self, folder: &Path) -> Order {
        let (key, direction) = self.sorts.recall(folder).unwrap_or_default();
        Order::new(key, direction).with_folders(self.folders)
    }

    pub fn adopt_sorts(&mut self, store: Box<dyn SortStore>) {
        self.services.sorts = store;
        self.load_sorts();
        self.enter(self.location.clone());
    }

    pub(super) fn load_sorts(&mut self) {
        match self.services.sorts.load() {
            Ok(sorts) => self.sorts = sorts,
            Err(error) => self.fail(error),
        }
    }

    pub(super) fn remember_order(&mut self, order: Order) {
        if self.search.is_some() || self.sidebar_page.is_some() {
            return;
        }
        self.sorts
            .remember(self.location.clone(), order.key, order.direction);
        if let Err(error) = self.services.sorts.save(&self.sorts) {
            self.fail(error);
        }
    }
}
