mod element;
#[cfg(test)]
mod running_tests;
mod shader;
mod snapshot;

use std::time::Instant;

use smithay::backend::renderer::element::{Element, Id};
use smithay::backend::renderer::gles::GlesRenderer;
use smithay::desktop::layer_map_for_output;
use smithay::output::Output;
use smithay::utils::{Logical, Point, Rectangle};
use smithay::wayland::shell::wlr_layer::Layer;

pub use self::element::GenieElement;
use crate::motion::genie::{Genie, shape};
use crate::motion::genies::Genies;
use crate::render::hdr::colorize::ColorElement;
use crate::state::Sparky;

pub fn insert(
    state: &Sparky,
    renderer: &mut GlesRenderer,
    output: &Output,
    composed: &mut Vec<ColorElement>,
) {
    let running = running(state.lock.is_locked(), &state.genies, Instant::now());
    if running.is_empty() {
        return;
    }
    let Some(origin) = state.space.output_geometry(output) else {
        return;
    };
    let program = match shader::program(renderer) {
        Ok(program) => program,
        Err(error) => {
            tracing::warn!("animação de minimizar sem shader: {error}");
            return;
        }
    };
    let scale = output.current_scale().fractional_scale();
    let at = slot(output, composed);
    for (genie, moment) in running {
        let Some(element) = drawn(state, renderer, &genie, moment, origin, scale, &program) else {
            continue;
        };
        composed.insert(at.min(composed.len()), ColorElement::Genie(element));
    }
}

fn running(locked: bool, genies: &Genies, now: Instant) -> Vec<(Genie, f32)> {
    match locked {
        true => Vec::new(),
        false => genies.active(now),
    }
}

fn drawn(
    state: &Sparky,
    renderer: &mut GlesRenderer,
    genie: &Genie,
    moment: f32,
    output: Rectangle<i32, Logical>,
    scale: f64,
    program: &smithay::backend::renderer::gles::GlesTexProgram,
) -> Option<GenieElement> {
    let shape = shape(genie.frame, genie.icon, moment);
    let bounds = Rectangle::<i32, Logical>::new(
        Point::from((shape.bounds.x, shape.bounds.y)),
        (shape.bounds.width, shape.bounds.height).into(),
    );
    if !bounds.overlaps(output) {
        return None;
    }
    let window = state.windows.get(genie.window)?;
    let taken = snapshot::snapshot(renderer, window, scale)?;
    let local = Rectangle::new(bounds.loc - output.loc, bounds.size);
    Some(GenieElement {
        id: taken.id,
        commit: taken.commit,
        texture: taken.texture,
        program: program.clone(),
        area: local.to_physical_precise_round(scale),
        shape,
        scale,
    })
}

fn slot(output: &Output, composed: &[ColorElement]) -> usize {
    let map = layer_map_for_output(output);
    let covering: Vec<Id> = [Layer::Overlay, Layer::Top]
        .into_iter()
        .flat_map(|layer| {
            map.layers_on(layer)
                .map(|surface| Id::from_wayland_resource(surface.wl_surface()))
                .collect::<Vec<_>>()
        })
        .collect();
    composed
        .iter()
        .rposition(|element| covering.contains(element.id()))
        .map_or(0, |index| index + 1)
}
