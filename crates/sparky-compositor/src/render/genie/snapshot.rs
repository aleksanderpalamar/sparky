use std::sync::{Arc, Mutex};

use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::damage::OutputDamageTracker;
use smithay::backend::renderer::element::AsRenderElements;
use smithay::backend::renderer::element::Id;
use smithay::backend::renderer::element::surface::WaylandSurfaceRenderElement;
use smithay::backend::renderer::gles::{GlesRenderer, GlesTexture};
use smithay::backend::renderer::utils::CommitCounter;
use smithay::backend::renderer::{Bind, Offscreen, Texture};
use smithay::desktop::Window;
use smithay::utils::{Buffer, Point, Scale, Size, Transform};
use smithay::wayland::compositor::with_states;
use smithay::wayland::seat::WaylandFocus;

const CLEAR: [f32; 4] = [0.0, 0.0, 0.0, 0.0];

#[derive(Debug)]
pub struct Snapshot {
    pub id: Id,
    pub commit: CommitCounter,
    pub texture: GlesTexture,
}

#[derive(Default, Clone)]
struct Kept(Arc<Mutex<Option<Snapshot>>>);

pub fn snapshot(renderer: &mut GlesRenderer, window: &Window, scale: f64) -> Option<Snapshot> {
    let surface = window.wl_surface()?.into_owned();
    let geometry = window.geometry();
    let physical = geometry.size.to_physical_precise_round(scale);
    if physical.w <= 0 || physical.h <= 0 {
        return None;
    }
    let size: Size<i32, Buffer> = (physical.w, physical.h).into();
    let kept = with_states(&surface, |states| {
        states
            .data_map
            .get_or_insert_threadsafe(Kept::default)
            .clone()
    });
    let mut kept = kept.0.lock().ok()?;
    let reusable = kept.as_ref().filter(|old| old.texture.size() == size);
    let (id, mut commit, mut texture) = match reusable {
        Some(old) => (old.id.clone(), old.commit, old.texture.clone()),
        None => (Id::new(), CommitCounter::default(), fresh(renderer, size)?),
    };
    draw(renderer, window, &mut texture, scale, physical).ok()?;
    commit.increment();
    *kept = Some(Snapshot {
        id: id.clone(),
        commit,
        texture: texture.clone(),
    });
    Some(Snapshot {
        id,
        commit,
        texture,
    })
}

fn fresh(renderer: &mut GlesRenderer, size: Size<i32, Buffer>) -> Option<GlesTexture> {
    renderer.create_buffer(Fourcc::Abgr8888, size).ok()
}

fn draw(
    renderer: &mut GlesRenderer,
    window: &Window,
    texture: &mut GlesTexture,
    scale: f64,
    physical: smithay::utils::Size<i32, smithay::utils::Physical>,
) -> Result<(), String> {
    let origin = (Point::default() - window.geometry().loc).to_physical_precise_round(scale);
    let elements: Vec<WaylandSurfaceRenderElement<GlesRenderer>> =
        window.render_elements(renderer, origin, Scale::from(scale), 1.0);
    let mut damage = OutputDamageTracker::new(physical, scale, Transform::Normal);
    let mut framebuffer = renderer.bind(texture).map_err(|error| error.to_string())?;
    damage
        .render_output(renderer, &mut framebuffer, 0, &elements, CLEAR)
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}
