use crate::app::state::Files;
use crate::domain::grid::ViewMode;
use crate::domain::scrollbar::{Grip, Leap, Span};
use crate::view::style::metrics;
use sparky_ui::style::SPACING;

impl Files {
    pub fn bar_span(&self) -> Span {
        Span {
            top: self.viewport.top(),
            visible: self.viewport.rows(),
            total: self.layout.row_count(self.listing.len()),
        }
    }

    pub fn bar_track(&self) -> f32 {
        let size = metrics(self.zooms);
        let pitch = match self.view_mode {
            ViewMode::Grid => size.tile_height + SPACING,
            ViewMode::List => size.row_height,
        };
        self.viewport.rows() as f32 * pitch
    }

    pub fn grab_bar(&mut self) {
        let Some(thumb) = self.bar_span().thumb(self.bar_track()) else {
            return;
        };
        self.grip = Grip::Holding {
            from: self.pointer.y,
            offset: thumb.offset,
        };
    }

    pub fn drag_bar(&mut self, y: f32) {
        let Grip::Holding { from, offset } = self.grip else {
            return;
        };
        let span = self.bar_span();
        let top = span.top_at(self.bar_track(), offset + y - from) as isize;
        self.scrolled(top - span.top as isize);
    }

    pub fn leap(&mut self, leap: Leap) {
        let page = self.viewport.rows() as isize;
        match leap {
            Leap::Up => self.scrolled(-page),
            Leap::Down => self.scrolled(page),
        }
    }

    pub fn let_go_of_bar(&mut self) {
        self.grip = Grip::Idle;
    }
}

#[cfg(test)]
#[path = "scrollbar_tests.rs"]
mod tests;
