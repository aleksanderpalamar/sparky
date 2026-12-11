use std::time::{Duration, Instant};

use sparky_tiling::WorkspaceId;

use super::fade::ease;

pub const DURATION: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offsets {
    pub leaving: i32,
    pub arriving: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
    gap: i32,
    start: i32,
    started: Instant,
}

impl Slide {
    pub fn new(from: WorkspaceId, to: WorkspaceId, width: i32, started: Instant) -> Self {
        let gap = gap(from, to, width);
        Self::starting_at(from, to, width, -gap, started)
    }

    pub fn starting_at(
        from: WorkspaceId,
        to: WorkspaceId,
        width: i32,
        start: i32,
        started: Instant,
    ) -> Self {
        Self {
            gap: gap(from, to, width),
            start,
            started,
        }
    }

    pub fn offsets(&self, now: Instant) -> Offsets {
        let left = 1.0 - ease(self.progress(now));
        let arriving = (self.start as f32 * left).round() as i32;
        Offsets {
            leaving: arriving + self.gap,
            arriving,
        }
    }

    pub fn done(&self, now: Instant) -> bool {
        self.progress(now) >= 1.0
    }

    fn progress(&self, now: Instant) -> f32 {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f32();
        (elapsed / DURATION.as_secs_f32()).clamp(0.0, 1.0)
    }
}

pub fn gap(from: WorkspaceId, to: WorkspaceId, width: i32) -> i32 {
    match to.0 > from.0 {
        true => -width,
        false => width,
    }
}
