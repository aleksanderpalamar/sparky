use std::time::{Duration, Instant};

use crate::clock::Clock;
use crate::cycle::{Cycle, Phase};
use crate::settings::{Field, Settings, Step, Switch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Ready,
    Running,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finished {
    pub ended: Phase,
    pub next: Phase,
    pub started: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pomodoro {
    settings: Settings,
    cycle: Cycle,
    clock: Clock,
    total: Duration,
}

impl Pomodoro {
    pub fn new(settings: Settings) -> Self {
        let cycle = Cycle::first();
        let total = settings.duration(cycle.phase);
        Self {
            settings,
            cycle,
            clock: Clock::Ready(total),
            total,
        }
    }

    pub fn settings(&self) -> Settings {
        self.settings
    }

    pub fn cycle(&self) -> Cycle {
        self.cycle
    }

    pub fn activity(&self) -> Activity {
        match self.clock {
            Clock::Ready(_) => Activity::Ready,
            Clock::Running(_) => Activity::Running,
            Clock::Paused(_) => Activity::Paused,
        }
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.clock.remaining(now)
    }

    pub fn progress(&self, now: Instant) -> f32 {
        let total = self.total.as_secs_f32();
        let left = self.remaining(now).as_secs_f32();
        match total > 0.0 {
            true => ((total - left) / total).clamp(0.0, 1.0),
            false => 0.0,
        }
    }

    pub fn toggle(&mut self, now: Instant) -> Option<Finished> {
        let finished = self.tick(now);
        if finished.is_none() {
            self.clock = self.clock.toggled(now);
        }
        finished
    }

    pub fn reset(&mut self) {
        self.refill();
    }

    pub fn select(&mut self, phase: Phase) {
        self.cycle = self.cycle.with_phase(phase);
        self.refill();
    }

    pub fn skip(&mut self, now: Instant) -> Finished {
        self.advance(now)
    }

    pub fn tick(&mut self, now: Instant) -> Option<Finished> {
        match self.clock {
            Clock::Running(until) if now >= until => Some(self.advance(until)),
            _ => None,
        }
    }

    pub fn adjust(&mut self, field: Field, step: Step) {
        self.replace(self.settings.adjusted(field, step));
    }

    pub fn switch(&mut self, switch: Switch) {
        self.settings = self.settings.toggled(switch);
    }

    pub fn replace(&mut self, settings: Settings) {
        self.settings = settings.clamped();
        self.cycle = self.cycle.within(&self.settings);
        if self.activity() == Activity::Ready {
            self.refill();
        }
    }

    fn advance(&mut self, now: Instant) -> Finished {
        let ended = self.cycle.phase;
        self.cycle = self.cycle.next(&self.settings);
        let started = self.cycle.phase.is_break() && self.settings.auto_breaks;
        self.refill();
        if started {
            self.clock = self.clock.toggled(now);
        }
        Finished {
            ended,
            next: self.cycle.phase,
            started,
        }
    }

    fn refill(&mut self) {
        self.total = self.settings.duration(self.cycle.phase);
        self.clock = Clock::Ready(self.total);
    }
}
