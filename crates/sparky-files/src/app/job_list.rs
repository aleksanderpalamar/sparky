use std::sync::atomic::{AtomicU64, Ordering};

use crate::app::jobs::{Job, Origin, Work};
use crate::app::message::OperationsEvent;
use crate::app::state::Files;
use crate::domain::claim::Claim;
use crate::domain::transfer::{Ending, Progress};
use crate::i18n;
use crate::transfer_job::Control;

static NEXT: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub work: Work,
    pub items: usize,
    pub ending: Ending,
}

impl Files {
    pub(super) fn begin_job(
        &mut self,
        work: Work,
        origin: Origin,
        claim: Claim,
    ) -> Option<(u64, Control)> {
        if self.jobs.iter().any(|job| job.claim.clashes(&claim)) {
            self.fail(i18n::text("job-overlap"));
            return None;
        }
        let id = NEXT.fetch_add(1, Ordering::SeqCst);
        let control = Control::default();
        self.jobs.push(Job {
            id,
            control: control.clone(),
            progress: Progress::default(),
            work,
            origin,
            claim,
        });
        Some((id, control))
    }

    pub(super) fn job_mut(&mut self, id: u64) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|job| job.id == id)
    }

    pub(super) fn finish_job(&mut self, id: u64, items: usize, ending: &Ending) -> Option<Job> {
        let index = self.jobs.iter().position(|job| job.id == id)?;
        let job = self.jobs.remove(index);
        self.finished.push(Finished {
            work: job.work,
            items,
            ending: ending.clone(),
        });
        Some(job)
    }

    pub fn cancel_job_id(&mut self, id: u64) {
        if let Some(job) = self.job_mut(id) {
            job.control.cancel.store(true, Ordering::SeqCst);
        }
    }

    pub fn pause_job(&mut self, id: u64, paused: bool) {
        if let Some(job) = self.job_mut(id) {
            job.control.paused.store(paused, Ordering::SeqCst);
        }
    }

    pub fn clear_history(&mut self) {
        self.finished.clear();
    }

    pub fn operations_event(&mut self, event: OperationsEvent) {
        match event {
            OperationsEvent::Open => self.operations = true,
            OperationsEvent::Close => self.operations = false,
            OperationsEvent::Cancel(id) => self.cancel_job_id(id),
            OperationsEvent::Pause(id) => self.pause_job(id, true),
            OperationsEvent::Resume(id) => self.pause_job(id, false),
            OperationsEvent::ClearHistory => self.clear_history(),
        }
    }

    pub fn busy(&self) -> bool {
        !self.jobs.is_empty()
    }
}
