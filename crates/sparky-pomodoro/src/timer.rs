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
}

impl Pomodoro {
    pub fn new(settings: Settings) -> Self {
        let cycle = Cycle::first();
        Self {
            settings,
            cycle,
            clock: Clock::Ready(settings.duration(cycle.phase)),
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
        let total = self.settings.duration(self.cycle.phase).as_secs_f32();
        let left = self.remaining(now).as_secs_f32();
        match total > 0.0 {
            true => ((total - left) / total).clamp(0.0, 1.0),
            false => 0.0,
        }
    }

    pub fn toggle(&mut self, now: Instant) {
        self.clock = self.clock.toggled(now);
    }

    pub fn reset(&mut self) {
        self.clock = self.full();
    }

    pub fn select(&mut self, phase: Phase) {
        self.cycle = self.cycle.with_phase(phase);
        self.clock = self.full();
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
            self.clock = self.full();
        }
    }

    fn advance(&mut self, now: Instant) -> Finished {
        let ended = self.cycle.phase;
        self.cycle = self.cycle.next(&self.settings);
        let started = self.cycle.phase.is_break() && self.settings.auto_breaks;
        self.clock = match started {
            true => self.full().toggled(now),
            false => self.full(),
        };
        Finished {
            ended,
            next: self.cycle.phase,
            started,
        }
    }

    fn full(&self) -> Clock {
        Clock::Ready(self.settings.duration(self.cycle.phase))
    }
}
