use iced::Size;

use super::keys::Reach;
use super::state::Files;
use crate::domain::grid::{Direction, ViewMode};
use crate::view::style::layout_for;

impl Files {
    pub fn resize(&mut self, size: Size) {
        self.size = size;
        self.layout = layout_for(self.view_mode, size);
        self.viewport.resize(
            self.layout.rows,
            self.listing.cursor() / self.layout.columns,
            self.layout.row_count(self.listing.len()),
        );
    }

    pub fn change_view(&mut self, mode: ViewMode) {
        self.view_mode = mode;
        self.resize(self.size);
    }

    pub fn move_cursor(&mut self, direction: Direction) {
        let index = self
            .layout
            .neighbor(self.listing.cursor(), self.listing.len(), direction);
        self.listing.select(index);
    }

    pub fn extend_selection(&mut self, reach: Reach) {
        let cursor = self.listing.cursor();
        let last = self.listing.len().saturating_sub(1);
        let page = self.layout.capacity();
        let target = match reach {
            Reach::Toward(direction) => self.layout.neighbor(cursor, self.listing.len(), direction),
            Reach::PageDown => (cursor + page).min(last),
            Reach::PageUp => cursor.saturating_sub(page),
            Reach::First => 0,
            Reach::Last => last,
        };
        self.listing.extend_to(target);
    }

    pub fn click(&mut self, index: usize) {
        if self.keys.shift() {
            self.listing.extend_to(index);
            return;
        }
        self.listing.select(index);
        self.pressed(index);
    }
}
