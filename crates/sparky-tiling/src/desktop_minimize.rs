use crate::desktop::Desktop;
use crate::ids::WindowId;

impl Desktop {
    pub fn minimize(&mut self, window: WindowId) -> bool {
        self.entries
            .values_mut()
            .any(|entry| entry.workspace.minimize(window))
    }

    pub fn restore(&mut self, window: WindowId) -> bool {
        let Some(id) = self
            .workspace_of(window)
            .filter(|_| self.is_minimized(window))
        else {
            return false;
        };
        let Some(entry) = self.entries.get(&id) else {
            return false;
        };
        let area = self
            .monitors
            .iter()
            .find(|monitor| monitor.name == entry.monitor)
            .or_else(|| self.focused_monitor())
            .map(|monitor| monitor.screen.area);
        let Some(area) = area else {
            return false;
        };
        let restored = self
            .entries
            .get_mut(&id)
            .is_some_and(|entry| entry.workspace.restore(window, area));
        if restored {
            self.focus_window(window);
        }
        restored
    }

    pub fn is_minimized(&self, window: WindowId) -> bool {
        self.entries
            .values()
            .any(|entry| entry.workspace.is_minimized(window))
    }
}
