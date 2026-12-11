use std::time::{Duration, Instant};

pub const DURATION: Duration = Duration::from_millis(200);
const SMALLEST: f32 = 0.95;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub opacity: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    way: Way,
    started: Instant,
}

impl Fade {
    pub fn new(way: Way, started: Instant) -> Self {
        Self { way, started }
    }

    pub fn way(&self) -> Way {
        self.way
    }

    pub fn look(&self, now: Instant) -> Look {
        let eased = ease(self.progress(now));
        let shown = match self.way {
            Way::In => eased,
            Way::Out => 1.0 - eased,
        };
        Look {
            opacity: shown,
            scale: SMALLEST + (1.0 - SMALLEST) * shown,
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

pub fn ease(progress: f32) -> f32 {
    1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3)
}
