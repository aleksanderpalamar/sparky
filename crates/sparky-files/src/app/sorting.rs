use std::ffi::OsStr;
use std::io;
use std::path::Path;

use fluent_bundle::FluentArgs;

use crate::app::state::Files;
use crate::domain::entry::{Entry, Meta};
use crate::domain::order::{Order, SortDirection, SortKey};
use crate::i18n;
use crate::ports::{Disk, TrashStore};

impl Files {
    pub fn arrange(&mut self, order: Order) {
        if self.sidebar_page.is_some() {
            return;
        }
        if order.needs_details() {
            for (at, name) in self.listing.unknown() {
                let meta = self.services.disk.detail(&self.location.join(&name));
                self.listing.learn(at, meta);
            }
        }
        self.listing.set_order(order);
        self.follow();
        self.inform(described(order));
        self.remember_order(order);
    }

    pub(super) fn listed(&self, path: &Path) -> io::Result<Vec<Entry>> {
        self.listed_in(path, self.listing.order())
    }

    pub(super) fn listed_in(&self, path: &Path, order: Order) -> io::Result<Vec<Entry>> {
        let mut entries = self.services.disk.list(path)?;
        if let Some(chooser) = &self.chooser {
            chooser.keep(&mut entries);
        }
        let disk = self.services.disk.as_ref();
        Ok(match self.trash_at(path) {
            Some(trash) => deletion_dated(disk, path, trash.as_ref(), entries),
            None => detailed(disk, path, order, entries),
        })
    }
}

fn deletion_dated(
    disk: &dyn Disk,
    dir: &Path,
    trash: &dyn TrashStore,
    entries: Vec<Entry>,
) -> Vec<Entry> {
    entries
        .into_iter()
        .map(|mut entry| {
            let size = entry_size(disk.detail(&dir.join(&entry.name)));
            let modified = trash.deleted(OsStr::new(&entry.name));
            entry.meta = Meta::Known { size, modified };
            entry
        })
        .collect()
}

fn entry_size(meta: Meta) -> u64 {
    match meta {
        Meta::Known { size, .. } => size,
        Meta::Pending => 0,
    }
}

pub(super) fn detailed(
    disk: &dyn Disk,
    dir: &Path,
    order: Order,
    mut entries: Vec<Entry>,
) -> Vec<Entry> {
    if order.needs_details() {
        for entry in &mut entries {
            entry.meta = disk.detail(&dir.join(&entry.name));
        }
    }
    entries
}

pub fn described(order: Order) -> String {
    let key = match order.key {
        SortKey::Name => "sort-name",
        SortKey::Size => "sort-size",
        SortKey::Modified => "sort-modified",
        SortKey::Type => "sort-type",
    };
    let mut args = FluentArgs::new();
    args.set("key", i18n::text(key));
    args.set("arrow", arrow(order.direction));
    i18n::message("sorted-by", Some(&args))
}

pub fn arrow(direction: SortDirection) -> &'static str {
    match direction {
        SortDirection::Ascending => "↑",
        SortDirection::Descending => "↓",
    }
}
