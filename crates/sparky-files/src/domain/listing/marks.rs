use std::collections::BTreeSet;

use crate::domain::listing::Listing;

impl Listing {
    pub fn toggle_at(&mut self, index: usize) {
        let Some(name) = self.get(index).map(|entry| entry.name.clone()) else {
            return;
        };
        if self.marked.is_empty()
            && let Some(current) = self.selected_name()
            && current != name
        {
            self.marked.insert(current);
        }
        match self.marked.remove(&name) {
            true => {
                self.anchor = None;
                self.cursor = None;
            }
            false => {
                self.marked.insert(name);
                self.select(index);
            }
        }
    }

    pub fn pick(&mut self, index: usize) {
        let marked = self.get(index).is_some_and(|entry| self.is_marked(entry));
        if !marked {
            self.marked.clear();
        }
        self.select(index);
    }

    pub fn collapse(&mut self, index: usize) {
        self.marked.clear();
        self.select(index);
    }

    pub fn deselect(&mut self) {
        self.marked.clear();
        self.anchor = None;
        self.cursor = None;
    }

    pub fn is_chosen(&self, index: usize) -> bool {
        self.cursor == Some(index) || self.get(index).is_some_and(|entry| self.is_marked(entry))
    }

    pub fn marked(&self) -> BTreeSet<String> {
        self.marked.clone()
    }

    pub fn band(&mut self, base: &BTreeSet<String>, covered: &[usize]) {
        let names: Vec<String> = covered
            .iter()
            .filter_map(|index| self.get(*index))
            .map(|entry| entry.name.clone())
            .collect();
        self.marked = base.iter().cloned().chain(names).collect();
        self.anchor = None;
        self.cursor = None;
    }
}
