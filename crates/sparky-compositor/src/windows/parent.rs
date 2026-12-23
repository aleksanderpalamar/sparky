use smithay::desktop::{Window, WindowSurface};
use sparky_tiling::WindowId;

use crate::state::Sparky;
use crate::windows::rules::Traits;
use crate::windows::traits::traits_of;

impl Sparky {
    pub fn traits_with_parent(&self, window: &Window) -> Traits {
        Traits {
            parent: self.parent_of(window),
            ..traits_of(window)
        }
    }

    fn parent_of(&self, window: &Window) -> Option<WindowId> {
        match window.underlying_surface() {
            WindowSurface::Wayland(toplevel) => {
                let parent = toplevel.parent()?;
                self.windows
                    .find(|known| {
                        known
                            .toplevel()
                            .is_some_and(|known| known.wl_surface() == &parent)
                    })
                    .map(|(id, _)| id)
            }
            WindowSurface::X11(x11) => {
                let parent = x11.is_transient_for()?;
                self.windows
                    .find(|known| {
                        known
                            .x11_surface()
                            .is_some_and(|known| known.window_id() == parent)
                    })
                    .map(|(id, _)| id)
            }
        }
    }
}
