use crate::geometry::Rect;
use crate::ids::WindowId;
use crate::workspace::{Fullscreen, Workspace};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shelved {
    window: WindowId,
    floating: Option<Rect>,
    fullscreen: Option<Fullscreen>,
}

impl Workspace {
    pub fn minimize(&mut self, window: WindowId) -> bool {
        if self.is_minimized(window) || !self.contains(window) {
            return false;
        }
        let floating = self
            .floating
            .iter()
            .find(|(known, _)| *known == window)
            .map(|(_, frame)| *frame);
        let fullscreen = self
            .fullscreen
            .filter(|(known, _)| *known == window)
            .map(|(_, mode)| mode);
        self.remove(window);
        self.minimized.push(Shelved {
            window,
            floating,
            fullscreen,
        });
        true
    }

    pub fn restore(&mut self, window: WindowId, area: Rect) -> bool {
        let Some(index) = self
            .minimized
            .iter()
            .position(|shelved| shelved.window == window)
        else {
            return false;
        };
        let shelved = self.minimized.remove(index);
        match shelved.floating {
            Some(frame) => self.add_floating(window, frame),
            None => self.add_tiled(window, area),
        }
        if let Some(mode) = shelved.fullscreen {
            self.fullscreen = Some((window, mode));
        }
        self.focus(window);
        true
    }

    pub fn is_minimized(&self, window: WindowId) -> bool {
        self.minimized
            .iter()
            .any(|shelved| shelved.window == window)
    }

    pub(crate) fn minimized_windows(&self) -> impl Iterator<Item = WindowId> + '_ {
        self.minimized.iter().map(|shelved| shelved.window)
    }

    pub(crate) fn forget_minimized(&mut self, window: WindowId) -> bool {
        let before = self.minimized.len();
        self.minimized.retain(|shelved| shelved.window != window);
        before != self.minimized.len()
    }
}
