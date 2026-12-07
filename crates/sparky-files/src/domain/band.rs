use std::ops::RangeInclusive;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cells {
    pub columns: usize,
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub top: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Area {
    pub fn between(start: (f32, f32), end: (f32, f32)) -> Self {
        Self {
            left: start.0.min(end.0),
            top: start.1.min(end.1),
            right: start.0.max(end.0),
            bottom: start.1.max(end.1),
        }
    }
}

pub fn covered(cells: Cells, area: Area, len: usize) -> Vec<usize> {
    let columns = span(area.left, area.right, cells.width, cells.gap)
        .map(|range| *range.start()..=(*range.end()).min(cells.columns.saturating_sub(1)));
    let rows = span(area.top, area.bottom, cells.height, cells.gap);
    let (Some(columns), Some(rows)) = (columns, rows) else {
        return Vec::new();
    };
    rows.flat_map(|row| {
        columns
            .clone()
            .map(move |column| (cells.top + row) * cells.columns + column)
    })
    .filter(|index| *index < len)
    .collect()
}

fn span(low: f32, high: f32, size: f32, gap: f32) -> Option<RangeInclusive<usize>> {
    let step = size + gap;
    if high < 0.0 || step <= 0.0 {
        return None;
    }
    let low = low.max(0.0);
    let first = (low / step).floor();
    let first = match low - first * step > size {
        true => first + 1.0,
        false => first,
    };
    let last = (high / step).floor();
    (first <= last).then_some(first as usize..=last as usize)
}
