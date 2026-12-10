use crate::settings::Settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Phase {
    Focus,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub const ALL: [Phase; 3] = [Phase::Focus, Phase::ShortBreak, Phase::LongBreak];

    pub fn is_break(self) -> bool {
        self != Phase::Focus
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cycle {
    pub phase: Phase,
    pub round: u8,
}

impl Cycle {
    pub fn first() -> Self {
        Self {
            phase: Phase::Focus,
            round: 1,
        }
    }

    pub fn next(self, settings: &Settings) -> Self {
        match self.phase {
            Phase::Focus if self.round >= settings.cycles => self.with_phase(Phase::LongBreak),
            Phase::Focus => self.with_phase(Phase::ShortBreak),
            Phase::ShortBreak if self.round >= settings.cycles => self.with_phase(Phase::LongBreak),
            Phase::ShortBreak => Self {
                phase: Phase::Focus,
                round: self.round.saturating_add(1),
            },
            Phase::LongBreak => Self::first(),
        }
    }

    pub fn with_phase(self, phase: Phase) -> Self {
        Self { phase, ..self }
    }

    pub fn within(self, settings: &Settings) -> Self {
        Self {
            round: self.round.clamp(1, settings.cycles.max(1)),
            ..self
        }
    }
}
