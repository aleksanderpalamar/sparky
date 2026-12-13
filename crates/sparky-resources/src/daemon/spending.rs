use std::time::{Duration, Instant};

use crate::application::Budget;
use crate::application::budget::{Usage, assess, cpu_percent, usage};
use crate::application::footprint::{Footprint, memory_limit};
use crate::platform::clock_ticks;
use crate::ports::Files;

const BUDGET_WINDOW: Duration = Duration::from_secs(60);

pub struct Spending {
    since: Instant,
    usage: Option<Usage>,
    ticks: f64,
    limit: Option<u64>,
}

impl Spending {
    pub fn start(files: &impl Files) -> Self {
        let ticks = clock_ticks();
        Self {
            since: Instant::now(),
            usage: usage(files, ticks),
            ticks,
            limit: memory_limit(files),
        }
    }

    pub fn check(&mut self, files: &impl Files, sensitive: bool) -> Option<(Budget, Footprint)> {
        let elapsed = self.since.elapsed();
        if elapsed < BUDGET_WINDOW {
            return None;
        }
        let now = usage(files, self.ticks);
        let seconds = elapsed.as_secs_f64();
        let result = self.usage.zip(now).map(|(before, after)| {
            let footprint = Footprint {
                cpu_percent: cpu_percent(before, after, seconds),
                rss_kib: after.rss_kib,
                limit_kib: self.limit,
            };
            (assess(before, after, seconds, sensitive), footprint)
        });
        self.since = Instant::now();
        self.usage = now;
        result
    }
}
