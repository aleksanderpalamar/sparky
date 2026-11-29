use std::thread;

use rustix::process::Signal;

use crate::adapters::extract::POLL;
use crate::domain::transfer::{Pace, Progress};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Run {
    Running,
    Stopped,
}

pub(super) fn steer(run: Run, pace: Pace) -> (Run, Option<Signal>) {
    match (run, pace) {
        (Run::Running, Pace::Hold) => (Run::Stopped, Some(Signal::STOP)),
        (Run::Stopped, Pace::Go) => (Run::Running, Some(Signal::CONT)),
        (run, _) => (run, None),
    }
}

pub(super) fn settle(advance: &mut dyn FnMut(Progress) -> Pace, progress: Progress) -> bool {
    loop {
        match advance(progress) {
            Pace::Go => return true,
            Pace::Stop => return false,
            Pace::Hold => thread::sleep(POLL),
        }
    }
}
