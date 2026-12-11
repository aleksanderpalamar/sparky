use super::state::Dock;
use crate::domain::bounce::Hop;
use crate::domain::presence::{Presence, presence};

impl Dock {
    pub fn start(&mut self, id: &str) {
        let Some(app) = self.apps.iter().find(|app| app.id == id) else {
            eprintln!("sparky-dock: {id} não está instalado");
            return;
        };
        let closed = presence(app, &self.windows) == Presence::Closed;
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
}
