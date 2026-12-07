use std::collections::BTreeSet;

use iced::{Point, Rectangle, Size};

use crate::app::state::{Files, Mode};
use crate::domain::band::{Area, covered};
use crate::view::style::{cells_for, metrics};

#[derive(Debug, Clone, Default)]
pub struct Banding {
    pointer: Point,
    band: Option<Band>,
}

#[derive(Debug, Clone)]
struct Band {
    start: Point,
    end: Point,
    base: BTreeSet<String>,
}

impl Banding {
    pub fn rectangle(&self) -> Option<Rectangle> {
        let band = self.band.as_ref()?;
        let corner = Point::new(band.start.x.min(band.end.x), band.start.y.min(band.end.y));
        let size = Size::new(
            (band.start.x - band.end.x).abs(),
            (band.start.y - band.end.y).abs(),
        );
        Some(Rectangle::new(corner, size))
    }
}

impl Files {
    pub fn area_moved(&mut self, point: Point) {
        self.banding.pointer = point;
        let Some(band) = self.banding.band.as_mut() else {
            return;
        };
        band.end = point;
        self.apply_band();
    }

    pub fn band_press(&mut self) {
        if !matches!(self.mode, Mode::Browse | Mode::Filter) || self.sidebar_page.is_some() {
            return;
        }
        let base = match self.keys.control() {
            true => self.listing.chosen().into_iter().collect(),
            false => BTreeSet::new(),
        };
        self.listing.band(&base, &[]);
        let at = self.banding.pointer;
        self.banding.band = Some(Band {
            start: at,
            end: at,
            base,
        });
    }

    pub fn band_release(&mut self) {
        self.banding.band = None;
    }

    fn apply_band(&mut self) {
        let Some(band) = self.banding.band.as_ref() else {
            return;
        };
        let (cells, origin) = cells_for(
            self.view_mode,
            self.size,
            metrics(self.zooms),
            self.layout,
            self.viewport.top(),
        );
        let area = Area::between(
            (band.start.x - origin, band.start.y - origin),
            (band.end.x - origin, band.end.y - origin),
        );
        let hit = covered(cells, area, self.listing.len());
        let base = band.base.clone();
        self.listing.band(&base, &hit);
    }
}
