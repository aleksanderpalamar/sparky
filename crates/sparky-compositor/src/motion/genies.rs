use std::time::Instant;

use sparky_tiling::WindowId;

use super::genie::{Genie, Way};

#[derive(Debug, Default)]
pub struct Genies {
    running: Vec<Genie>,
}

impl Genies {
    pub fn begin(&mut self, genie: Genie, now: Instant) {
        self.running.retain(|running| running.moment(now).is_some());
        let Some(index) = self
            .running
            .iter()
            .position(|running| running.window == genie.window)
        else {
            self.running.push(genie);
            return;
        };
        let current = self.running[index];
        self.running[index] = match current.way == genie.way {
            true => current,
            false => current.reversed(now).aimed(genie.frame, genie.icon),
        };
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.running.iter().any(|genie| genie.moment(now).is_some())
    }

    pub fn active(&self, now: Instant) -> Vec<(Genie, f32)> {
        self.running
            .iter()
            .filter_map(|genie| genie.moment(now).map(|moment| (*genie, moment)))
            .collect()
    }

    pub fn hides(&self, window: WindowId, now: Instant) -> bool {
        self.running.iter().any(|genie| {
            genie.window == window && genie.way == Way::Restore && genie.moment(now).is_some()
        })
    }

    pub fn forget(&mut self, window: WindowId) {
        self.running.retain(|genie| genie.window != window);
    }
}
