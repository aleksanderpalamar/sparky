use std::collections::BTreeSet;

mod arrangement;
mod detail;
mod marks;
mod range;

use crate::domain::entry::Entry;
use crate::domain::order::{Order, sort};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Hidden {
    #[default]
    Concealed,
    Shown,
}

impl Hidden {
    pub fn toggled(self) -> Self {
        match self {
            Hidden::Concealed => Hidden::Shown,
            Hidden::Shown => Hidden::Concealed,
        }
    }

    fn allows(self, entry: &Entry) -> bool {
        self == Hidden::Shown || !entry.hidden()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Listing {
    entries: Vec<Entry>,
    shown: Vec<usize>,
    hidden: Hidden,
    filter: String,
    marked: BTreeSet<String>,
    cursor: Option<usize>,
    order: Order,
    anchor: Option<String>,
}

impl Listing {
    pub fn new(entries: Vec<Entry>, hidden: Hidden) -> Self {
        Self::arranged(entries, hidden, Order::default())
    }

    pub fn arranged(mut entries: Vec<Entry>, hidden: Hidden, order: Order) -> Self {
        sort(&mut entries, order);
        let mut listing = Self {
            entries,
            hidden,
            order,
            ..Self::default()
        };
        listing.refresh();
        listing
    }

    pub fn replace(&mut self, mut entries: Vec<Entry>) {
        let selected = self.selected_name();
        sort(&mut entries, self.order);
        self.marked
            .retain(|name| entries.iter().any(|entry| &entry.name == name));
        self.entries = entries;
        self.refresh();
        self.restore(selected);
    }

    pub fn visible(&self) -> impl Iterator<Item = &Entry> {
        self.shown
            .iter()
            .filter_map(|index| self.entries.get(*index))
    }

    pub fn len(&self) -> usize {
        self.shown.len()
    }

    pub fn total_len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&Entry> {
        self.entries.get(*self.shown.get(index)?)
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    pub fn selected(&self) -> Option<&Entry> {
        self.get(self.cursor?)
    }

    pub fn move_by(&mut self, delta: isize) {
        let target = match self.cursor {
            Some(cursor) => cursor.saturating_add_signed(delta),
            None => 0,
        };
        self.select(target.min(self.len().saturating_sub(1)));
    }

    pub fn first(&mut self) {
        self.select(0);
    }

    pub fn last(&mut self) {
        self.select(self.len().saturating_sub(1));
    }

    pub fn ensure_selection(&mut self) {
        if self.cursor.is_none() {
            self.first();
        }
    }

    pub fn select(&mut self, index: usize) {
        self.anchor = None;
        if index < self.len() {
            self.cursor = Some(index);
        }
    }

    pub fn select_name(&mut self, name: &str) {
        let found = self.visible().position(|entry| entry.name == name);
        match found {
            Some(index) => self.select(index),
            None => self.anchor = None,
        }
    }

    pub fn toggle_mark(&mut self) {
        let Some(name) = self.selected_name() else {
            return;
        };
        if !self.marked.remove(&name) {
            self.marked.insert(name);
        }
    }

    pub fn is_marked(&self, entry: &Entry) -> bool {
        self.marked.contains(&entry.name)
    }

    pub fn marked_count(&self) -> usize {
        self.marked.len()
    }

    pub fn clear_marks(&mut self) {
        self.anchor = None;
        self.marked.clear();
    }

    pub fn select_all(&mut self) {
        self.marked = self.visible().map(|entry| entry.name.clone()).collect();
    }

    pub fn chosen(&self) -> Vec<String> {
        match self.marked.is_empty() {
            true => self.selected_name().into_iter().collect(),
            false => self.marked.iter().cloned().collect(),
        }
    }

    fn selected_name(&self) -> Option<String> {
        self.selected().map(|entry| entry.name.clone())
    }

    fn refresh(&mut self) {
        let needle = self.filter.to_lowercase();
        self.shown = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| self.hidden.allows(entry))
            .filter(|(_, entry)| entry.name.to_lowercase().contains(&needle))
            .map(|(index, _)| index)
            .collect();
        self.cursor = self
            .cursor
            .and_then(|cursor| self.len().checked_sub(1).map(|last| cursor.min(last)));
    }
}
