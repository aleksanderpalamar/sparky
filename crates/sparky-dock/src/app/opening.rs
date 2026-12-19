use sparky_ipc::{GlassRect, Toggle};

use super::state::Dock;
use crate::domain::app::App;
use crate::domain::bounce::Hop;
use crate::domain::presence::{Presence, presence};

impl Dock {
    pub fn start(&mut self, id: &str) {
        let Some(app) = self.apps.iter().find(|app| app.id == id) else {
            eprintln!("sparky-dock: {id} não está instalado");
            return;
        };
        let closed = presence(app, &self.windows) == Presence::Closed;
        if !closed && self.toggled(app) {
            return;
        }
        if let Err(error) = self.starter.start(&app.launch) {
            eprintln!("sparky-dock: não abriu {}: {error}", app.name);
            return;
        }
        if closed && !self.hops.iter().any(|hop| hop.id == id) {
            self.hops.push(Hop::new(id, std::time::Instant::now()));
        }
    }

    pub fn lift(&self, id: &str) -> f32 {
        self.hops
            .iter()
            .find(|hop| hop.id == id)
            .map_or(0.0, |hop| hop.lift)
    }

    fn toggled(&self, app: &App) -> bool {
        let Some(toggler) = self.toggler.as_ref() else {
            return false;
        };
        let windows = self
            .windows
            .iter()
            .filter(|seen| app.owns(&seen.app_id))
            .map(|seen| seen.id)
            .collect();
        match toggler.toggle(windows, self.icon_of(&app.id)) {
            Ok(Toggle::Minimized | Toggle::Restored) => true,
            Ok(Toggle::Absent) => false,
            Err(error) => {
                eprintln!(
                    "sparky-dock: o compositor não minimizou {}: {error}",
                    app.name
                );
                false
            }
        }
    }

    fn icon_of(&self, id: &str) -> GlassRect {
        let entries = self.pinned.resolve(&self.apps);
        let found = entries
            .iter()
            .position(|app| app.id == id)
            .and_then(|index| {
                let surface = self.surface?.size;
                self.layout().app_box(entries.len(), index, surface)
            });
        let [x, y, width, height] = found.unwrap_or_default();
        GlassRect {
            x,
            y,
            width,
            height,
        }
    }
}
