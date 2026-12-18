use iced::{Size, Task};

use super::drop::Gesture;
use super::keys::Reach;
use super::message::Message;
use super::state::Files;
use crate::domain::grid::{Direction, ViewMode};
use crate::domain::preferences::Change;
use crate::domain::zoom::{Toward, ZoomStep};
use crate::view::style::{layout_for, metrics};

impl Files {
    pub fn resize(&mut self, size: Size) {
        self.size = size;
        self.layout = layout_for(self.view_mode, size, metrics(self.zooms));
        self.viewport.resize(
            self.layout.rows,
            self.cursor_row(),
            self.layout.row_count(self.listing.len()),
        );
    }

    pub fn zoom(&mut self, step: ZoomStep) {
        self.zooms.apply(self.view_mode, step);
        self.resize(self.size);
        self.store_change(Change::Zoom(self.view_mode, self.zooms.of(self.view_mode)));
    }

    pub fn scrolled(&mut self, lines: isize) {
        self.viewport
            .scroll(lines, self.layout.row_count(self.listing.len()));
    }

    pub fn wheel(&mut self, rows: f32, toward: Toward) {
        match (self.keys.control(), toward) {
            (true, Toward::Up) => self.zoom(ZoomStep::In),
            (true, Toward::Down) => self.zoom(ZoomStep::Out),
            (true, Toward::Still) => {}
            (false, _) => {
                let lines = self.wheel_carry.take(rows);
                self.scrolled(lines);
            }
        }
    }

    pub fn change_view(&mut self, mode: ViewMode) {
        self.view_mode = mode;
        self.resize(self.size);
    }

    pub fn move_cursor(&mut self, direction: Direction) {
        let Some(cursor) = self.listing.cursor() else {
            self.listing.first();
            return;
        };
        let index = self.layout.neighbor(cursor, self.listing.len(), direction);
        self.listing.select(index);
    }

    pub fn extend_selection(&mut self, reach: Reach) {
        let cursor = match (self.listing.cursor(), reach) {
            (Some(cursor), _) => cursor,
            (None, Reach::Toward(_)) => {
                self.listing.first();
                return;
            }
            (None, _) => {
                self.listing.first();
                0
            }
        };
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
        if !self.keys.control() {
            self.listing.pick(index);
        }
        self.pressed(index);
        if matches!(self.gesture, Gesture::Idle) {
            self.settle(index);
        }
    }

    pub fn settled(&mut self, index: usize) -> Task<Message> {
        self.settle(index);
        match self.keys.control() {
            true => Task::none(),
            false => self.single_click(index),
        }
    }

    fn settle(&mut self, index: usize) {
        match self.keys.control() {
            true => self.listing.toggle_at(index),
            false => self.listing.collapse(index),
        }
    }
}
