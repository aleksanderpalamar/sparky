use fluent_bundle::FluentArgs;

use crate::app::jobs::{Job, Pending, Work};
use crate::domain::transfer::Action;
use crate::i18n;

pub fn conflict(pending: &Pending) -> String {
    let mut args = FluentArgs::new();
    let index = pending.decided.len();
    args.set("count", pending.sources.len());
    args.set("index", index + 1);
    let name = pending
        .sources
        .get(index)
        .and_then(|source| source.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    args.set("name", name);
    let key = match pending.sources.len() {
        1 => "conflict-question",
        _ => "conflict-item",
    };
    i18n::message(key, Some(&args))
}

pub fn progress(job: &Job) -> String {
    let key = match job.work {
        Work::Transfer(Action::Copy) => "job-copying",
        Work::Transfer(Action::Move) => "job-moving",
        Work::Extract => "job-extracting",
    };
    let mut args = FluentArgs::new();
    args.set("done", job.progress.items_done);
    args.set("total", job.progress.items_total);
    args.set("percent", job.progress.percent());
    i18n::message(key, Some(&args))
}

pub fn running(jobs: &[Job]) -> String {
    let done: u64 = jobs.iter().map(|job| job.progress.bytes_done).sum();
    let total: u64 = jobs.iter().map(|job| job.progress.bytes_total).sum();
    let percent = (done * 100).checked_div(total).unwrap_or(0);
    let mut args = FluentArgs::new();
    args.set("count", jobs.len());
    args.set("percent", percent);
    i18n::message("jobs-running", Some(&args))
}
