use std::time::Instant;

use smithay::backend::renderer::element::AsRenderElements;
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer, Texture};
use smithay::desktop::Window;
use smithay::utils::{Logical, Point, Scale};
use sparky_tiling::workspace_groups::Tabs;
use sparky_tiling::{Placement, Rect};

use crate::layout::stacking::stacked;
use crate::render::border;
use crate::render::elements::SparkyElement;
use crate::render::tabs::tab_elements;
use crate::state::Sparky;

pub struct Target {
    pub origin: Point<i32, Logical>,
    pub scale: Scale<f64>,
}

impl Target {
    fn shifted(&self, by: i32) -> Self {
        Self {
            origin: self.origin - Point::from((by, 0)),
            scale: self.scale,
        }
    }
}

pub struct Shown<'a> {
    pub above: &'a [&'a Placement],
    pub below: &'a [&'a Placement],
    pub bars: &'a [Tabs],
}

pub fn sliding<R>(
    state: &mut Sparky,
    renderer: &mut R,
    output: &str,
    shown: Shown<'_>,
    target: &Target,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let (arriving, departing) = match state.slides.on(output, Instant::now()) {
        Some(frame) => (frame.arriving, owned(frame.departing)),
        None => (0, Vec::new()),
    };
    let arriving = target.shifted(arriving);
    let mut elements = windows(state, renderer, shown.above, shown.bars, &arriving);
    elements.extend(windows(state, renderer, shown.below, shown.bars, &arriving));
    for (offset, placements) in departing {
        let away = target.shifted(offset);
        let (above, below) = stacked(&placements);
        elements.extend(windows(state, renderer, &above, &[], &away));
        elements.extend(windows(state, renderer, &below, &[], &away));
    }
    elements
}

fn windows<R>(
    state: &mut Sparky,
    renderer: &mut R,
    placements: &[&Placement],
    bars: &[Tabs],
    target: &Target,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let mut elements = Vec::new();
    let now = Instant::now();
    for placement in placements {
        if state.genies.hides(placement.window, now) {
            continue;
        }
        let Some(window) = state.windows.get(placement.window).cloned() else {
            continue;
        };
        let location = state
            .space
            .element_location(&window)
            .unwrap_or_else(|| state.content_origin(placement));
        elements.extend(drawn(&window, location, renderer, target));
        let width = border::border_width(placement, state.border());
        let frame = relative(placement.frame, target.origin);
        let color = state.colors.for_focus(placement.focused);
        let edges = state
            .frames
            .elements(placement.window, frame, width, color, target.scale);
        elements.extend(edges.into_iter().map(SparkyElement::Solid));
        let bar = bars
            .iter()
            .find(|bar| bar.members.get(bar.active) == Some(&placement.window));
        if let Some(bar) = bar {
            let area = relative(bar.frame, target.origin);
            elements.extend(tab_elements(state, renderer, bar, area, target.scale));
        }
    }
    elements
}

pub fn surface<R>(
    space: &smithay::desktop::Space<Window>,
    window: &Window,
    renderer: &mut R,
    target: &Target,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let Some(location) = space.element_location(window) else {
        return Vec::new();
    };
    drawn(window, location, renderer, target)
}

fn drawn<R>(
    window: &Window,
    location: Point<i32, Logical>,
    renderer: &mut R,
    target: &Target,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let origin = location - window.geometry().loc - target.origin;
    window.render_elements(
        renderer,
        origin.to_physical_precise_round(target.scale),
        target.scale,
        1.0,
    )
}

fn relative(frame: Rect, origin: Point<i32, Logical>) -> Rect {
    Rect::new(
        frame.x - origin.x,
        frame.y - origin.y,
        frame.width,
        frame.height,
    )
}

fn owned(departing: Vec<(i32, &[Placement])>) -> Vec<(i32, Vec<Placement>)> {
    departing
        .into_iter()
        .map(|(offset, placements)| (offset, placements.to_vec()))
        .collect()
}
