use crate::desktop::Desktop;
use crate::ids::{WindowId, WorkspaceId};
use crate::workspace::Screen;

impl Desktop {
    pub fn move_to_workspace(&mut self, window: WindowId, target: WorkspaceId, follow: bool) {
        let (Some(source), Some((_, here, fallback))) =
            (self.workspace_of(window), self.focused_target())
        else {
            return;
        };
        if source == target {
            return;
        }
        let floating = self
            .entries
            .get(&source)
            .is_some_and(|entry| entry.workspace.is_floating(window));
        if let Some(entry) = self.entries.get_mut(&source) {
            entry.workspace.remove(window);
        }
        let home = self.entry_mut(target, &here).monitor.clone();
        let screen = self.screen_named(&home).unwrap_or(fallback);
        let (width, height) = self.style.float_size;
        let destination = &mut self.entry_mut(target, &home).workspace;
        match floating {
            true => destination.add_floating(window, screen.area.centered(width, height)),
            false => destination.add_tiled(window, screen.area),
        }
        match follow {
            true => self.focus_window(window),
            false => self.forget_empty(),
        }
    }

    fn screen_named(&self, name: &str) -> Option<Screen> {
        self.monitors
            .iter()
            .find(|monitor| monitor.name == name)
            .map(|monitor| monitor.screen)
    }
}
