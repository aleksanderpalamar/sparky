use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use iced::Task;
use iced::futures::Stream;

use crate::app::background::background;
use crate::app::extraction::ExtractReport;
use crate::app::message::Message;
use crate::app::state::{Files, Mode};
use crate::domain::claim::Claim;
use crate::domain::clip::Clip;
use crate::domain::transfer::{Action, Conflict, Outcome, Progress};
use crate::domain::undo::TrashEntry;
use crate::i18n;
use crate::operations::{self, Planned};
use crate::ports::Transfer;
use crate::transfer_job::{Control, execute};

#[derive(Debug, Clone)]
pub struct Job {
    pub id: u64,
    pub control: Control,
    pub progress: Progress,
    pub work: Work,
    pub origin: Origin,
    pub claim: Claim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Transfer(Action),
    Extract,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    User,
    Pasted(Clip),
    Dropped,
    Undo(Vec<TrashEntry>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub clip: Clip,
    pub into: PathBuf,
    pub names: Vec<String>,
    pub origin: Origin,
}

#[derive(Debug, Clone)]
pub enum JobEvent {
    Progress(Progress),
    Done(Outcome),
    Extracted(ExtractReport),
}

impl Files {
    pub fn paste(&mut self) -> Task<Message> {
        let Some(clip) = self.clipboard_clip() else {
            self.inform(i18n::text("nothing-to-paste"));
            return Task::none();
        };
        let into = self.location.clone();
        self.transfer_from(clip.clone(), into, Origin::Pasted(clip))
    }

    pub fn transfer(&mut self, clip: Clip, into: PathBuf) -> Task<Message> {
        self.transfer_from(clip, into, Origin::User)
    }

    pub fn transfer_from(&mut self, clip: Clip, into: PathBuf, origin: Origin) -> Task<Message> {
        let names = operations::conflicts(&clip, &into, self.services.disk.as_ref());
        if !names.is_empty() {
            self.mode = Mode::Conflict(Pending {
                clip,
                into,
                names,
                origin,
            });
            return Task::none();
        }
        self.start_transfer(clip, into, Conflict::KeepBoth, origin)
    }

    pub fn resolve_conflict(&mut self, choice: Conflict) -> Task<Message> {
        let Mode::Conflict(pending) = std::mem::replace(&mut self.mode, Mode::Browse) else {
            return Task::none();
        };
        self.start_transfer(pending.clip, pending.into, choice, pending.origin)
    }

    pub fn cancel_job(&mut self) -> bool {
        let Some(job) = self.jobs.last() else {
            return false;
        };
        job.control.cancel.store(true, Ordering::SeqCst);
        self.inform(i18n::text("job-cancelling"));
        true
    }

    pub fn job_event(&mut self, id: u64, event: JobEvent) {
        match event {
            JobEvent::Progress(progress) => {
                if let Some(job) = self.job_mut(id) {
                    job.progress = progress;
                }
            }
            JobEvent::Done(outcome) => {
                let items = outcome.completed.len();
                if let Some(Job {
                    work: Work::Transfer(action),
                    origin,
                    ..
                }) = self.finish_job(id, items, &outcome.ending)
                {
                    self.transferred(action, origin, outcome);
                }
            }
            JobEvent::Extracted(report) => {
                let items = report.done.len();
                if self.finish_job(id, items, &report.ending).is_some() {
                    self.extracted(report);
                }
            }
        }
    }

    fn start_transfer(
        &mut self,
        clip: Clip,
        into: PathBuf,
        conflict: Conflict,
        origin: Origin,
    ) -> Task<Message> {
        let planned = match operations::plan(&clip, &into, self.services.disk.as_ref(), conflict) {
            Ok(planned) => planned,
            Err(failure) => {
                self.fail(failure);
                return Task::none();
            }
        };
        let action = match clip {
            Clip::Copy(_) => Action::Copy,
            Clip::Cut(_) => Action::Move,
        };
        self.run_job(planned, action, origin)
    }

    pub(super) fn run_job(
        &mut self,
        planned: Planned,
        action: Action,
        origin: Origin,
    ) -> Task<Message> {
        let claim = Claim::of(&planned.steps);
        let Some((id, control)) = self.begin_job(Work::Transfer(action), origin, claim) else {
            return Task::none();
        };
        let transfer = self.services.transfer.clone();
        Task::run(run(planned, transfer, control), move |event| {
            Message::Job(id, event)
        })
    }
}

fn run(
    planned: Planned,
    transfer: Arc<dyn Transfer>,
    control: Control,
) -> impl Stream<Item = JobEvent> {
    background(move |send| {
        let outcome = execute(
            planned.steps,
            planned.skipped,
            transfer.as_ref(),
            &control,
            &mut |step| send(JobEvent::Progress(step)),
        );
        send(JobEvent::Done(outcome));
    })
}
