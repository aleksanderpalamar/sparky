use super::encoding::Sample;
use super::learning::{Learner, Plan, Verdict};
use super::learning_support::{small, wave};
use crate::neural::Hybrid;

pub const PATIENCE: usize = 2_000_000;

pub fn units(count: usize) -> impl FnMut() -> bool {
    let mut left = count;
    move || {
        let more = left > 0;
        left = left.saturating_sub(1);
        more
    }
}

pub fn plan() -> Plan {
    Plan {
        epochs: 2,
        ..small()
    }
}

pub fn rows() -> Vec<Sample> {
    let mut learner = Learner::new(plan());
    wave(&mut learner, 400);
    learner.samples().copied().collect()
}

pub fn learner(incumbent: Option<Hybrid>) -> Learner {
    let mut learner = Learner::new(plan());
    learner.resume(rows(), incumbent);
    learner
}

pub fn reviewing(learner: &mut Learner) -> bool {
    for _ in 0..PATIENCE {
        if learner.is_reviewing() {
            return true;
        }
        if learner.advance(None, &mut units(1)) != Verdict::Training {
            return false;
        }
    }
    false
}

pub fn round(learner: &mut Learner, active: Option<&Hybrid>, slice: usize) -> Verdict {
    for _ in 0..PATIENCE {
        match learner.advance(active, &mut units(slice)) {
            Verdict::Training => continue,
            other => return other,
        }
    }
    Verdict::Training
}
