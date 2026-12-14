use super::diagnosis::Tally;
use super::plan::Plan;
use super::progress::{Outcome, outcome};
use super::validation::Errors;
use crate::neural::Hybrid;

pub enum Judged {
    Promoted(Hybrid, Errors),
    Rejected(Errors, Outcome, Option<Hybrid>),
}

pub enum Choice {
    Fresh,
    Previous,
}

pub fn prefer(fresh: &Tally, previous: Option<&Tally>) -> Choice {
    match previous.is_some_and(|previous| score(previous) <= score(fresh)) {
        true => Choice::Previous,
        false => Choice::Fresh,
    }
}

pub fn judge(plan: &Plan, model: Hybrid, candidate: Errors, current: Option<f64>) -> Judged {
    let finite = model.params.is_finite();
    match outcome(plan.margin, &candidate, current, finite) {
        Outcome::Promoted => Judged::Promoted(model, candidate),
        Outcome::Unstable => Judged::Rejected(candidate, Outcome::Unstable, None),
        rejected => Judged::Rejected(candidate, rejected, Some(model)),
    }
}

fn score(tally: &Tally) -> f64 {
    tally
        .errors(true)
        .neural
        .filter(|value| value.is_finite())
        .unwrap_or(f64::INFINITY)
}
