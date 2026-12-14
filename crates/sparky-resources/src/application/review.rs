use super::diagnosis::Tally;
use super::encoding::Sample;
use super::selection::{Choice, prefer};
use super::validation::{Holdout, Pass};
use crate::neural::Hybrid;

pub struct Rivals<'a> {
    pub previous: Option<&'a Hybrid>,
    pub active: Option<&'a Hybrid>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    Fresh,
    Previous,
    Active,
    Done,
}

impl Turn {
    fn next(self) -> Self {
        match self {
            Self::Fresh => Self::Previous,
            Self::Previous => Self::Active,
            Self::Active | Self::Done => Self::Done,
        }
    }
}

#[derive(Default)]
struct Scores {
    fresh: Tally,
    previous: Option<Tally>,
    active: Option<Tally>,
}

impl Scores {
    fn record(&mut self, turn: Turn, tally: Tally) {
        match turn {
            Turn::Fresh => self.fresh = tally,
            Turn::Previous => self.previous = Some(tally),
            Turn::Active => self.active = Some(tally),
            Turn::Done => {}
        }
    }
}

pub struct Report {
    pub model: Hybrid,
    pub diagnosis: Tally,
    pub current: Option<f64>,
}

pub struct Review {
    holdout: Holdout,
    fresh: Hybrid,
    turn: Turn,
    pass: Pass,
    scores: Scores,
}

impl Review {
    pub fn new(rows: Vec<Sample>, split: usize, fresh: Hybrid) -> Self {
        let holdout = Holdout::new(rows, split);
        Self {
            pass: holdout.pass(),
            holdout,
            fresh,
            turn: Turn::Fresh,
            scores: Scores::default(),
        }
    }

    pub fn advance(&mut self, rivals: &Rivals, more: &mut impl FnMut() -> bool) -> bool {
        while self.turn != Turn::Done {
            let model = match self.turn {
                Turn::Fresh => Some(&self.fresh),
                Turn::Previous => rivals.previous,
                Turn::Active | Turn::Done => rivals.active,
            };
            if model.is_some() {
                if !self.holdout.advance(&mut self.pass, model, more) {
                    return false;
                }
                let finished = std::mem::replace(&mut self.pass, self.holdout.pass());
                self.scores.record(self.turn, finished.into_tally());
            }
            self.turn = self.turn.next();
        }
        true
    }

    pub fn report(self, rivals: &Rivals) -> Report {
        let current = self
            .scores
            .active
            .and_then(|tally| tally.errors(true).neural);
        let earlier = rivals.previous.zip(self.scores.previous);
        let choice = prefer(&self.scores.fresh, earlier.as_ref().map(|(_, tally)| tally));
        let (model, diagnosis) = match (choice, earlier) {
            (Choice::Previous, Some((model, tally))) => (model.clone(), tally),
            _ => (self.fresh, self.scores.fresh),
        };
        Report {
            model,
            diagnosis,
            current,
        }
    }
}
