use std::collections::HashMap;
use std::time::Instant;

use sparky_tiling::{Placement, WorkspaceId};

use super::slide::{Slide, gap};

#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub output: String,
    pub workspace: WorkspaceId,
    pub width: i32,
    pub placements: Vec<Placement>,
}

#[derive(Debug, PartialEq)]
pub struct Frame<'a> {
    pub arriving: i32,
    pub departing: Vec<(i32, &'a [Placement])>,
}

#[derive(Debug)]
struct Moving {
    slide: Slide,
    groups: Vec<(i32, Vec<Placement>)>,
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

    pub fn on(&self, output: &str, now: Instant) -> Option<Frame<'_>> {
        let moving = self.moving.get(output)?;
        if moving.slide.done(now) {
            return None;
        }
        let offsets = moving.slide.offsets(now);
        Some(Frame {
            arriving: offsets.arriving,
            departing: moving
                .groups
                .iter()
                .map(|(gap, placements)| (offsets.leaving + gap, placements.as_slice()))
                .collect(),
        })
    }

    pub fn animating(&self, now: Instant) -> bool {
        self.moving.values().any(|moving| !moving.slide.done(now))
    }

    fn began(&self, current: &Shown, now: Instant) -> Option<Moving> {
        let before = self.seen.get(&current.output)?;
        if before.workspace == current.workspace {
            return None;
        }
        let (from, to, width) = (before.workspace, current.workspace, current.width);
        let gap = gap(from, to, width);
        let frame = self.on(&current.output, now);
        let slide = match &frame {
            Some(frame) => Slide::starting_at(from, to, width, frame.arriving - gap, now),
            None => Slide::new(from, to, width, now),
        };
        let trailing = frame
            .into_iter()
            .flat_map(|frame| {
                let here = frame.arriving;
                frame
                    .departing
                    .into_iter()
                    .map(move |(offset, placements)| (offset - here, placements.to_vec()))
            })
            .filter(|(trail, _)| *trail != -gap);
        let groups = std::iter::once((0, before.placements.clone()))
            .chain(trailing)
            .map(|(gap, placements)| (gap, gone(placements, current)))
            .filter(|(_, placements)| !placements.is_empty())
            .collect();
        Some(Moving { slide, groups })
    }
}

fn gone(placements: Vec<Placement>, current: &Shown) -> Vec<Placement> {
    placements
        .into_iter()
        .filter(|placement| {
            !current
                .placements
                .iter()
                .any(|kept| kept.window == placement.window)
        })
        .collect()
}
