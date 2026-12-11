use std::time::Instant;

use super::state::Dock;
use crate::domain::layout::{Visibility, slots};
use crate::domain::magnify::targets;
use crate::domain::motion::Ease;
use crate::domain::presence::{Presence, presence};

const ZOOM_PACE: f32 = 0.06;
const SLIDE_PACE: f32 = 0.08;
const LONGEST_FRAME: f32 = 0.1;

pub fn aim(dock: &mut Dock) {
    let hidden = dock.visibility() == Visibility::Hidden;
    dock.slide.aim(if hidden { 1.0 } else { 0.0 });
    let count = dock.pinned.resolve(&dock.apps).len();
    let still = hidden || dock.menu.is_some() || dock.drag.as_ref().is_some_and(|drag| drag.moved);
    let pointer = dock.pointer.filter(|_| !still).map(|point| point.x);
    let layout = dock.layout();
    let surface = dock.surface.map_or(0.0, |geometry| geometry.size.0 as f32);
    let wanted = targets(
        pointer,
        &layout.centers(count, surface),
        layout.slot + layout.gap(),
    );
    dock.zoom.resize(wanted.len(), Ease::at(1.0));
    for (ease, target) in dock.zoom.iter_mut().zip(wanted) {
        ease.aim(target);
    }
}

pub fn animating(dock: &Dock) -> bool {
    !dock.slide.settled() || dock.zoom.iter().any(|ease| !ease.settled()) || !dock.hops.is_empty()
}

pub fn land(dock: &mut Dock) {
    let now = dock.clock.unwrap_or_else(Instant::now);
    let windows = &dock.windows;
    let apps = &dock.apps;
    for hop in &mut dock.hops {
        let shown = apps
            .iter()
            .find(|app| app.id == hop.id)
            .is_some_and(|app| presence(app, windows) != Presence::Closed);
        if shown {
            hop.bounce.land(hop.elapsed(now));
        }
    }
}

fn hop(dock: &mut Dock, now: Instant) {
    dock.hops
        .retain_mut(|hop| match hop.bounce.lift(hop.elapsed(now)) {
            Some(lift) => {
                hop.lift = lift;
                true
            }
            None => false,
        });
}

pub fn advance(dock: &mut Dock, now: Instant) {
    let elapsed = dock
        .clock
        .map_or(0.0, |last| now.duration_since(last).as_secs_f32())
        .min(LONGEST_FRAME);
    dock.slide.step(elapsed, SLIDE_PACE);
    for ease in &mut dock.zoom {
        ease.step(elapsed, ZOOM_PACE);
    }
    hop(dock, now);
    dock.clock = animating(dock).then_some(now);
}

pub fn scales(dock: &Dock, pinned: usize) -> Vec<f32> {
    let mut scales: Vec<f32> = dock.zoom.iter().map(|ease| ease.value).collect();
    scales.resize(slots(pinned), 1.0);
    scales
}
