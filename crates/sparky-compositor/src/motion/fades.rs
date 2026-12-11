use std::collections::HashMap;
use std::time::Instant;

use super::fade::{Fade, Look, Way};

const FADED: [&str; 2] = ["sparky-launcher", "sparky-launcher-system"];

pub fn faded(namespace: &str) -> bool {
    FADED.contains(&namespace)
}

#[derive(Debug, Default)]
pub struct Fades {
    active: HashMap<String, Fade>,
}

impl Fades {
    pub fn begin(&mut self, namespace: &str, way: Way, now: Instant) {
        if faded(namespace) {
            self.active
                .insert(namespace.to_owned(), Fade::new(way, now));
        }
    }

    pub fn look(&self, namespace: &str, now: Instant) -> Option<Look> {
        let fade = self.active.get(namespace)?;
        match (fade.way(), fade.done(now)) {
            (Way::In, true) => None,
            _ => Some(fade.look(now)),
        }
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.active.values().any(|fade| !fade.done(now))
    }

    pub fn forget(&mut self, namespace: &str) {
        self.active.remove(namespace);
    }
}
