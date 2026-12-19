use std::sync::Mutex;

use smithay::backend::renderer::element::{Element, Id};
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::output::Output;
use smithay::wayland::compositor::with_states;

use super::anchor::anchors;
use super::element::GlassElement;
use super::panes::{Pane, panes};
use super::shaders::Shaders;
use super::state::GlassState;
use crate::render::elements::SparkyElement;
use crate::render::hdr::colorize::{ColorElement, colorize};
use crate::state::Sparky;

pub fn compose(
    state: &Sparky,
    renderer: &mut GlesRenderer,
    output: &Output,
    elements: Vec<SparkyElement<GlesRenderer>>,
) -> Vec<ColorElement> {
    let wanted = panes(state, output)
        .into_iter()
        .map(|pane| (Id::from_wayland_resource(&pane.surface), pane))
        .collect();
    let anchored = anchors(elements.iter().map(Element::id), wanted);
    let mut composed = colorize(state, renderer, elements);
    glaze(renderer, output, anchored, &mut composed);
    crate::render::genie::insert(state, renderer, output, &mut composed);
    composed
}

fn glaze(
    renderer: &mut GlesRenderer,
    output: &Output,
    anchored: Vec<(usize, Pane)>,
    composed: &mut Vec<ColorElement>,
) {
    if anchored.is_empty() {
        return;
    }
    let shaders = match Shaders::get(renderer) {
        Ok(shaders) => shaders,
        Err(error) => {
            tracing::warn!("frosted glass sem shaders: {error}");
            return;
        }
    };
    let scale = output.current_scale().fractional_scale();
    for (index, pane) in anchored.into_iter().rev() {
        if let Some(glass) = glass(&pane, shaders.clone(), scale) {
            composed.insert(index + 1, ColorElement::Glass(glass));
        }
    }
}

fn glass(pane: &Pane, shaders: Shaders, scale: f64) -> Option<GlassElement> {
    with_states(&pane.surface, |states| {
        let slot = states
            .data_map
            .get_or_insert_threadsafe(|| Mutex::new(GlassState::default()));
        let mut state = slot.lock().ok()?;
        GlassElement::new(
            shaders,
            &mut state,
            pane.region.clone(),
            scale,
            pane.radius,
            pane.alpha,
        )
    })
}
