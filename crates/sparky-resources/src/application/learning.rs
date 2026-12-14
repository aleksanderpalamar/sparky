use std::collections::VecDeque;
use std::time::Instant;

use super::diagnosis::Tally;
use super::encoding::{Example, Sample, example_at};
pub use super::plan::{Plan, shape};
use super::practice::Practice;
use super::progress::{Outcome, Progress};
use super::reference::Base;
use super::review::{Report, Review, Rivals};
use super::selection::{Judged, judge};
use super::validation::Errors;
use crate::neural::Hybrid;

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Waiting,
    Training,
    Promoted(Box<Hybrid>, Errors),
    Rejected(Errors, Outcome),
}

enum Stage {
    Idle,
    Practising(Box<Practice>),
    Reviewing(Box<Review>),
}

pub struct Learner {
    plan: Plan,
    parameters: usize,
    history: VecDeque<Sample>,
    stage: Stage,
    incumbent: Option<Hybrid>,
    diagnosis: Option<Tally>,
    updates: usize,
}

impl Learner {
    pub fn new(plan: Plan) -> Self {
        let parameters = Hybrid::new(shape(&plan), plan.seed).params.len();
        Self {
            plan,
            parameters,
            history: VecDeque::with_capacity(plan.capacity),
            stage: Stage::Idle,
            incumbent: None,
            diagnosis: None,
            updates: 0,
        }
    }

    pub fn samples(&self) -> impl Iterator<Item = &Sample> {
        self.history.iter()
    }

    pub fn incumbent(&self) -> Option<&Hybrid> {
        self.incumbent.as_ref()
    }

    pub fn updates(&self) -> usize {
        self.updates
    }

    pub fn diagnosis(&self) -> Option<&Tally> {
        self.diagnosis.as_ref()
    }

    pub fn resume(&mut self, samples: Vec<Sample>, incumbent: Option<Hybrid>) {
        let skip = samples.len().saturating_sub(self.plan.capacity);
        self.history = samples.into_iter().skip(skip).collect();
        self.incumbent = incumbent.filter(|model| model.params.len() == self.parameters);
    }

    pub fn record(&mut self, sample: Sample) {
        if self.history.len() == self.plan.capacity {
            self.history.pop_front();
        }
        self.history.push_back(sample);
    }

    pub fn progress(&self) -> Progress {
        Progress {
            collected: self.history.len(),
            needed: self.plan.minimum,
            window: self.plan.capacity,
            epoch: self.epoch(),
            epochs: self.plan.epochs,
            parameters: self.parameters,
            ..Progress::default()
        }
    }

    pub fn step(&mut self, active: Option<&Hybrid>, deadline: Instant) -> Verdict {
        self.advance(active, &mut || Instant::now() < deadline)
    }

    pub fn advance(&mut self, active: Option<&Hybrid>, more: &mut impl FnMut() -> bool) -> Verdict {
        match std::mem::replace(&mut self.stage, Stage::Idle) {
            Stage::Idle if self.history.len() < self.plan.minimum => Verdict::Waiting,
            Stage::Idle => {
                let origin = self.incumbent.as_ref().or(active);
                let practice = Practice::start(&self.plan, &self.history, origin);
                self.practise(Box::new(practice), more)
            }
            Stage::Practising(practice) if practice.finished(&self.plan) => {
                self.updates = practice.updates();
                self.review(Box::new(practice.into_review()), active, more)
            }
            Stage::Practising(practice) => self.practise(practice, more),
            Stage::Reviewing(review) => self.review(review, active, more),
        }
    }

    pub fn is_reviewing(&self) -> bool {
        matches!(self.stage, Stage::Reviewing(_))
    }

    fn practise(
        &mut self,
        mut practice: Box<Practice>,
        more: &mut impl FnMut() -> bool,
    ) -> Verdict {
        practice.advance(&self.plan, more);
        self.stage = Stage::Practising(practice);
        Verdict::Training
    }

    fn review(
        &mut self,
        mut review: Box<Review>,
        active: Option<&Hybrid>,
        more: &mut impl FnMut() -> bool,
    ) -> Verdict {
        let rivals = Rivals {
            previous: self.incumbent.as_ref(),
            active,
        };
        if !review.advance(&rivals, more) {
            self.stage = Stage::Reviewing(review);
            return Verdict::Training;
        }
        let report = review.report(&rivals);
        self.conclude(report)
    }

    fn conclude(&mut self, report: Report) -> Verdict {
        let errors = report.diagnosis.errors(true);
        self.diagnosis = Some(report.diagnosis);
        match judge(&self.plan, report.model, errors, report.current) {
            Judged::Promoted(model, errors) => {
                self.incumbent = None;
                Verdict::Promoted(Box::new(model), errors)
            }
            Judged::Rejected(errors, Outcome::NoData, _) => {
                Verdict::Rejected(errors, Outcome::NoData)
            }
            Judged::Rejected(errors, outcome, incumbent) => {
                self.incumbent = incumbent;
                Verdict::Rejected(errors, outcome)
            }
        }
    }

    fn epoch(&self) -> usize {
        match &self.stage {
            Stage::Idle => 0,
            Stage::Practising(practice) => practice.epoch(),
            Stage::Reviewing(_) => self.plan.epochs,
        }
    }

    #[cfg(test)]
    pub fn starting_point(&self) -> Option<&Hybrid> {
        match &self.stage {
            Stage::Practising(practice) => Some(practice.model()),
            _ => None,
        }
    }

    pub fn cancel(&mut self) {
        self.stage = Stage::Idle;
        self.incumbent = None;
    }

    pub fn forget(&mut self) {
        self.cancel();
        self.history.clear();
        self.diagnosis = None;
    }
}

pub fn lesson(rows: &[Sample], bases: &[Base], split: usize, end: usize) -> Option<Example> {
    example_at(rows.get(..split)?, bases.get(..split)?, end)
}
