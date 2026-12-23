use crate::desktop::Desktop;
use crate::geometry::Rect;
use crate::ids::{WindowId, WorkspaceId};

struct Anchor {
    workspace: WorkspaceId,
    monitor: String,
    over: Rect,
    bounds: Rect,
}

impl Desktop {
    pub(crate) fn add_dialog(
        &mut self,
        window: WindowId,
        parent: Option<WindowId>,
        size: (i32, i32),
    ) {
        let Some(anchor) = parent
            .and_then(|parent| self.anchor_of(parent))
            .or_else(|| self.screen_anchor())
        else {
            return;
        };
        let frame = kept_inside(centered_over(anchor.over, size), anchor.bounds);
        self.entry_mut(anchor.workspace, &anchor.monitor)
            .workspace
            .add_floating(window, frame);
    }

    fn anchor_of(&self, parent: WindowId) -> Option<Anchor> {
        let workspace = self.workspace_of(parent)?;
        let monitor = self.entries.get(&workspace)?.monitor.clone();
        let bounds = self
            .monitors
            .iter()
            .find(|known| known.name == monitor)?
            .screen
            .area;
        let over = self
            .arrange()
            .into_iter()
            .flat_map(|(_, placements)| placements)
            .find(|placement| placement.window == parent)
            .map_or(bounds, |placement| placement.frame);
        Some(Anchor {
            workspace,
            monitor,
            over,
            bounds,
        })
    }

    fn screen_anchor(&self) -> Option<Anchor> {
        let monitor = self.focused_monitor()?;
        Some(Anchor {
            workspace: self.shown(monitor),
            monitor: monitor.name.clone(),
            over: monitor.screen.area,
            bounds: monitor.screen.area,
        })
    }
}

fn centered_over(over: Rect, (width, height): (i32, i32)) -> Rect {
    Rect::new(
        over.x + (over.width - width) / 2,
        over.y + (over.height - height) / 2,
        width,
        height,
    )
}

fn kept_inside(frame: Rect, bounds: Rect) -> Rect {
    let width = frame.width.min(bounds.width);
    let height = frame.height.min(bounds.height);
    let x = frame.x.clamp(bounds.x, bounds.x + bounds.width - width);
    let y = frame.y.clamp(bounds.y, bounds.y + bounds.height - height);
    Rect::new(x, y, width, height)
}
