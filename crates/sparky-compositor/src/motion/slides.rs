use std::collections::HashMap;
use std::time::Instant;

use sparky_tiling::{Placement, WorkspaceId};

use super::slide::{Offsets, Slide};

#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub output: String,
    pub workspace: WorkspaceId,
    pub width: i32,
    pub placements: Vec<Placement>,
}

#[derive(Debug)]
struct Moving {
    slide: Slide,
    leaving: Vec<Placement>,
}

#[derive(Debug, Default)]
pub struct Slides {
    seen: HashMap<String, Shown>,
    moving: HashMap<String, Moving>,
}

impl Slides {
    pub fn observe(&mut self, shown: Vec<Shown>, now: Instant) {
        self.moving.retain(|_, moving| !moving.slide.done(now));
        for current in shown {
            if let Some(moving) = self.began(&current, now) {
                self.moving.insert(current.output.clone(), moving);
            }
            self.seen.insert(current.output.clone(), current);
        }
    }

    pub fn on(&self, output: &str, now: Instant) -> Option<(Offsets, &[Placement])> {
        let moving = self.moving.get(output)?;
        (!moving.slide.done(now)).then(|| (moving.slide.offsets(now), moving.leaving.as_slice()))
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.moving.values().any(|moving| !moving.slide.done(now))
    }

    fn began(&self, current: &Shown, now: Instant) -> Option<Moving> {
        let before = self.seen.get(&current.output)?;
        if before.workspace == current.workspace {
            return None;
        }
        let stays = |placement: &&Placement| {
            current
                .placements
                .iter()
                .any(|kept| kept.window == placement.window)
        };
        Some(Moving {
            slide: Slide::new(before.workspace, current.workspace, current.width, now),
            leaving: before
                .placements
                .iter()
                .filter(|p| !stays(p))
                .copied()
                .collect(),
        })
    }
}
