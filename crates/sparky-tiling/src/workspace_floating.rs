use crate::geometry::Rect;
use crate::ids::WindowId;
use crate::workspace::Workspace;

impl Workspace {
    pub fn set_floating_frame(&mut self, window: WindowId, frame: Rect) {
        if let Some((_, current)) = self.floating.iter_mut().find(|(known, _)| *known == window) {
            *current = frame;
        }
    }

    pub fn translate_floating(&mut self, dx: i32, dy: i32) {
        for (_, frame) in &mut self.floating {
            frame.x += dx;
            frame.y += dy;
        }
    }
}
