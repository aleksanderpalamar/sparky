use smithay::backend::renderer::{ImportAll, ImportMem, Renderer, Texture};
use smithay::desktop::layer_map_for_output;
use smithay::output::Output;
use smithay::utils::Scale;
use smithay::wayland::shell::wlr_layer::Layer as ShellLayer;
use sparky_tiling::Placement;
use sparky_tiling::workspace_groups::Tabs;

use crate::layout::stacking::{Stratum, covers, strata};
use crate::render::elements::SparkyElement;
use crate::render::layers::{Layered, layer_elements};
use crate::render::lock::lock_elements;
use crate::render::wallpaper::wallpaper_element;
use crate::render::windows::{Shown, Target, sliding, surface};
use crate::state::Sparky;

pub fn output_elements<R>(
    state: &mut Sparky,
    renderer: &mut R,
    output: &Output,
) -> Vec<SparkyElement<R>>
where
    R: Renderer + ImportAll + ImportMem,
    R::TextureId: Clone + Texture + Send + 'static,
{
    let Some(geometry) = state.space.output_geometry(output) else {
        return Vec::new();
    };
    let target = Target {
        origin: geometry.loc,
        scale: Scale::from(output.current_scale().fractional_scale()),
    };
    if state.lock.is_locked() {
        return lock_elements(state, renderer, output, target.scale);
    }
    let placements = placements_on(state, &output.name());
    let bars = tabs_on(state, &output.name());
    let (above, below): (Vec<&Placement>, Vec<&Placement>) = placements
        .iter()
        .rev()
        .partition(|placement| covers(placement));
    let map = layer_map_for_output(output);
    let mut elements = Vec::new();
    for stratum in strata(state.stacking.cover(&output.name())) {
        let shell = match stratum {
            Stratum::Overlay => ShellLayer::Overlay,
            Stratum::Top => ShellLayer::Top,
            Stratum::Bottom => ShellLayer::Bottom,
            Stratum::Background => ShellLayer::Background,
            Stratum::Unmanaged => {
                for window in state.unmanaged.iter().rev() {
                    elements.extend(surface(&state.space, window, renderer, &target));
                }
                continue;
            }
            Stratum::Windows => {
                let shown = Shown {
                    above: &above,
                    below: &below,
                    bars: &bars,
                };
                elements.extend(sliding(state, renderer, &output.name(), shown, &target));
                continue;
            }
        };
        let layered = Layered {
            map: &map,
            fades: &state.fades,
            scale: target.scale,
        };
        elements.extend(layer_elements(&layered, renderer, shell));
    }
    elements.extend(wallpaper_element(state, renderer, output, geometry.size));
    elements
}

fn placements_on(state: &Sparky, output: &str) -> Vec<Placement> {
    state
        .desktop
        .arrange()
        .into_iter()
        .find(|(name, _)| name == output)
        .map(|(_, placements)| placements)
        .unwrap_or_default()
}

fn tabs_on(state: &Sparky, output: &str) -> Vec<Tabs> {
    state
        .desktop
        .tabs()
        .into_iter()
        .find(|(name, _)| name == output)
        .map(|(_, tabs)| tabs)
        .unwrap_or_default()
}
