use std::time::Instant;

use smithay::desktop::Window;
use smithay::output::Output;
use smithay::utils::{Logical, Point, Rectangle};
use smithay::wayland::seat::WaylandFocus;
use sparky_ipc::GlassArea;

use super::panes::{Owner, Pane, asked, owner, pane, popups};
use crate::state::Sparky;
use crate::windows::traits::traits_of;

pub fn windows(state: &Sparky, output: &Output, origin: Point<i32, Logical>) -> Vec<Pane> {
    let frame = state.slides.on(&output.name(), Instant::now());
    let arriving = frame.as_ref().map_or(0, |frame| frame.arriving);
    let mut found: Vec<Pane> = state
        .windows
        .iter()
        .filter(|(_, window)| state.space.outputs_for_element(window).contains(output))
        .filter_map(|(_, window)| Some((window, state.space.element_location(window)?)))
        .flat_map(|(window, location)| at(window, location - origin + beside(arriving)))
        .collect();
    let departing = frame.map(|frame| frame.departing).unwrap_or_default();
    let placed = departing.into_iter().flat_map(|(offset, placements)| {
        placements.iter().map(move |placement| (offset, placement))
    });
    for (offset, placement) in placed {
        let Some(window) = state.windows.get(placement.window) else {
            continue;
        };
        let location = state.content_origin(placement) - origin + beside(offset);
        found.extend(at(window, location));
    }
    found
}

fn at(window: &Window, location: Point<i32, Logical>) -> Vec<Pane> {
    let Some(surface) = window.wl_surface().map(|surface| surface.into_owned()) else {
        return Vec::new();
    };
    let by = owner(&traits_of(window).app_id);
    let own = asked(&surface, location - window.geometry().loc).or_else(|| match by {
        Owner::Sparky => pane(
            surface.clone(),
            &GlassArea::Whole,
            Rectangle::new(location, window.geometry().size),
        ),
        Owner::Other => None,
    });
    own.into_iter()
        .chain(popups(&surface, location, by))
        .collect()
}

fn beside(by: i32) -> Point<i32, Logical> {
    Point::from((by, 0))
}
