use std::ops::RangeInclusive;
use std::time::Duration;

use crate::cycle::Phase;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Focus,
    ShortBreak,
    LongBreak,
    Cycles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switch {
    AutoBreaks,
    Sound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Less,
    More,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub focus: u8,
    pub short_break: u8,
    pub long_break: u8,
    pub cycles: u8,
    pub auto_breaks: bool,
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            focus: 25,
            short_break: 5,
            long_break: 15,
            cycles: 4,
            auto_breaks: false,
            sound: true,
        }
    }
}

pub fn range(field: Field) -> RangeInclusive<u8> {
    match field {
        Field::Focus => 1..=120,
        Field::ShortBreak => 1..=30,
        Field::LongBreak => 1..=60,
        Field::Cycles => 1..=12,
    }
}

impl Settings {
    pub fn value(&self, field: Field) -> u8 {
        match field {
            Field::Focus => self.focus,
            Field::ShortBreak => self.short_break,
            Field::LongBreak => self.long_break,
            Field::Cycles => self.cycles,
        }
    }

    pub fn enabled(&self, switch: Switch) -> bool {
        match switch {
            Switch::AutoBreaks => self.auto_breaks,
            Switch::Sound => self.sound,
        }
    }

    pub fn adjusted(self, field: Field, step: Step) -> Self {
        let current = self.value(field);
        let wanted = match step {
            Step::Less => current.saturating_sub(1),
            Step::More => current.saturating_add(1),
        };
        self.with(field, wanted)
    }

    pub fn toggled(mut self, switch: Switch) -> Self {
        match switch {
            Switch::AutoBreaks => self.auto_breaks = !self.auto_breaks,
            Switch::Sound => self.sound = !self.sound,
        }
        self
    }

    pub fn clamped(self) -> Self {
        [
            Field::Focus,
            Field::ShortBreak,
            Field::LongBreak,
            Field::Cycles,
        ]
        .into_iter()
        .fold(self, |settings, field| {
            settings.with(field, settings.value(field))
        })
    }

    pub fn duration(&self, phase: Phase) -> Duration {
        let minutes = match phase {
            Phase::Focus => self.focus,
            Phase::ShortBreak => self.short_break,
            Phase::LongBreak => self.long_break,
        };
        Duration::from_secs(u64::from(minutes) * 60)
    }

    fn with(mut self, field: Field, value: u8) -> Self {
        let limits = range(field);
        let value = value.clamp(*limits.start(), *limits.end());
        match field {
            Field::Focus => self.focus = value,
            Field::ShortBreak => self.short_break = value,
            Field::LongBreak => self.long_break = value,
            Field::Cycles => self.cycles = value,
        }
        self
    }
}
