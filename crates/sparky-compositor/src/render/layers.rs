use std::time::Instant;

use smithay::backend::renderer::element::AsRenderElements;
use smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement;
use smithay::backend::renderer::element::utils::RescaleRenderElement;
use smithay::backend::renderer::{ImportAll, ImportMem, Renderer, Texture};
use smithay::desktop::{LayerMap, LayerSurface};
use smithay::utils::{Logical, Physical, Point, Rectangle, Scale};
use smithay::wayland::shell::wlr_layer::Layer as ShellLayer;

use crate::motion::fade::Look;
use crate::motion::fades::Fades;
use crate::render::elements::SparkyElement;

pub struct Layered<'a> {
    pub map: &'a LayerMap,
    pub fades: &'a Fades,
    pub scale: Scale<f64>,
}

pub fn layer_elements<R>(
    layered: &Layered<'_>,
    renderer: &mut R,
    layer: ShellLayer,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let now = Instant::now();
    layered
        .map
        .layers_on(layer)
        .rev()
        .filter_map(|surface| Some((surface, layered.map.layer_geometry(surface)?)))
        .flat_map(|(surface, geometry)| {
            let look = layered.fades.look(surface.namespace(), now);
            drawn(surface, geometry, look, renderer, layered.scale)
        })
        .collect()
}

fn drawn<R>(
    surface: &LayerSurface,
    geometry: Rectangle<i32, Logical>,
    look: Option<Look>,
    renderer: &mut R,
    scale: Scale<f64>,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let opacity = look.map_or(1.0, |look| look.opacity);
    let elements = AsRenderElements::<R>::render_elements::<WaylandSurfaceRenderElement<R>>(
        surface,
        renderer,
        geometry.loc.to_physical_precise_round(scale),
        scale,
        opacity,
    );
    let Some(look) = look else {
        return elements.into_iter().map(SparkyElement::Surface).collect();
    };
    let center = middle(geometry, scale);
    elements
        .into_iter()
        .map(|element| {
            SparkyElement::Rescaled(RescaleRenderElement::from_element(
                element,
                center,
                f64::from(look.scale),
            ))
        })
        .collect()
}

fn middle(geometry: Rectangle<i32, Logical>, scale: Scale<f64>) -> Point<i32, Physical> {
    let center = geometry.loc + Point::from((geometry.size.w / 2, geometry.size.h / 2));
    center.to_physical_precise_round(scale)
}
