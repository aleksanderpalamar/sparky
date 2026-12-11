use smithay::utils::{Logical, Point, Rectangle};

use super::panes::Pane;
use crate::motion::fade::Look;

pub fn shrunk(
    rect: Rectangle<i32, Logical>,
    center: Point<i32, Logical>,
    scale: f32,
) -> Rectangle<i32, Logical> {
    let scale = f64::from(scale);
    let toward = |value: i32, middle: i32| {
        (f64::from(middle) + f64::from(value - middle) * scale).round() as i32
    };
    let left = toward(rect.loc.x, center.x);
    let top = toward(rect.loc.y, center.y);
    let right = toward(rect.loc.x + rect.size.w, center.x);
    let bottom = toward(rect.loc.y + rect.size.h, center.y);
    Rectangle::new((left, top).into(), (right - left, bottom - top).into())
}

pub fn faded(pane: Pane, look: Look, geometry: Rectangle<i32, Logical>) -> Pane {
    let center = geometry.loc + Point::from((geometry.size.w / 2, geometry.size.h / 2));
    Pane {
        region: pane
            .region
            .into_iter()
            .map(|rect| shrunk(rect, center, look.scale))
            .collect(),
        alpha: look.opacity,
        ..pane
    }
}
