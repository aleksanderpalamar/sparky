use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Clock {
    Ready(Duration),
    Running(Instant),
    Paused(Duration),
}

impl Clock {
    pub fn remaining(self, now: Instant) -> Duration {
        match self {
            Clock::Ready(left) | Clock::Paused(left) => left,
            Clock::Running(until) => until.saturating_duration_since(now),
        }
    }

    pub fn toggled(self, now: Instant) -> Self {
        match self {
            Clock::Ready(left) | Clock::Paused(left) => Clock::Running(now + left),
            Clock::Running(until) => Clock::Paused(until.saturating_duration_since(now)),
        }
    }
}
