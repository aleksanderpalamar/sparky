use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iced::Task;

use crate::app::background::background;
use crate::app::jobs::{JobEvent, Origin, Work};
use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::archive::{Extraction, Unpack, extractable};
use crate::domain::claim::Claim;
use crate::domain::transfer::Ending;
use crate::domain::undo::Record;
use crate::i18n;
use crate::ports::Archiver;
use crate::transfer_job::Control;

const INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone)]
pub struct ExtractReport {
    pub done: Vec<PathBuf>,
    pub ending: Ending,
    pub locked: Option<Locked>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locked {
    pub unpack: Unpack,
    pub rest: Vec<Unpack>,
}

impl Files {
    pub fn extract(&mut self) -> Task<Message> {
        let unpacks = self
            .archives()
            .into_iter()
            .map(|archive| Unpack {
                into: archive.parent().unwrap_or(Path::new("/")).to_path_buf(),
                archive,
                passphrase: None,
            })
            .collect();
        self.run_extract(unpacks)
    }

    pub(super) fn run_extract(&mut self, unpacks: Vec<Unpack>) -> Task<Message> {
        if unpacks.is_empty() {
            return Task::none();
        }
        let archives: Vec<PathBuf> = unpacks
            .iter()
            .map(|unpack| unpack.archive.clone())
            .collect();
        let claim = Claim::reading(&archives);
        let Some((id, control)) = self.begin_job(Work::Extract, Origin::User, claim) else {
            return Task::none();
        };
        self.listing.clear_marks();
        let archiver = self.services.archiver.clone();
        let stream = background(move |send| {
            let report = extract_all(unpacks, archiver.as_ref(), &control, send);
            send(JobEvent::Extracted(report));
        });
        Task::run(stream, move |event| Message::Job(id, event))
    }

    pub(super) fn extracted(&mut self, report: ExtractReport) {
        self.refresh();
        for path in &report.done {
            self.journal.push(Record::Created(path.clone()));
        }
        let last = report
            .done
            .last()
            .filter(|last| last.parent() == Some(&self.location));
        if let Some(name) = last.and_then(|last| last.file_name()) {
            self.listing.select_name(&name.to_string_lossy());
        }
        let count = report.done.len();
        if let Some(locked) = report.locked {
            self.ask_passphrase(locked);
            return;
        }
        match (&report.ending, report.done.as_slice()) {
            (Ending::Finished, [only]) => self.inform(i18n::with(
                "extracted-into",
                "name",
                only.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            )),
            (Ending::Finished, _) => self.inform(i18n::counted("extracted-many", count)),
            (Ending::Cancelled, _) => self.inform(i18n::counted("job-cancelled", count)),
            (Ending::Failed { name, error }, _) => self.fail(format!("{name}: {error}")),
        }
    }

    pub(super) fn archives(&self) -> Vec<PathBuf> {
        self.listing
            .chosen()
            .into_iter()
            .filter(|name| {
                self.listing
                    .find(name)
                    .is_some_and(|entry| !entry.is_directory())
            })
            .filter(|name| extractable(name).is_some())
            .map(|name| self.location.join(name))
            .collect()
    }
}

fn extract_all(
    unpacks: Vec<Unpack>,
    archiver: &dyn Archiver,
    control: &Control,
    send: &dyn Fn(JobEvent),
) -> ExtractReport {
    let mut done = Vec::new();
    let mut last = Instant::now()
        .checked_sub(INTERVAL)
        .unwrap_or_else(Instant::now);
    let mut pending = unpacks.into_iter();
    while let Some(unpack) = pending.next() {
        let archive = &unpack.archive;
        let passphrase = unpack.passphrase.as_deref();
        let result = archiver.extract(archive, &unpack.into, passphrase, &mut |progress| {
            if last.elapsed() >= INTERVAL || progress.items_done == progress.items_total {
                send(JobEvent::Progress(progress));
                last = Instant::now();
            }
            control.pace()
        });
        let ending = match result {
            Ok(Extraction::Done(path)) => {
                done.push(path);
                continue;
            }
            Ok(Extraction::Cancelled) => Ending::Cancelled,
            Ok(Extraction::Locked) => {
                let locked = Locked {
                    rest: pending.collect(),
                    unpack,
                };
                return ExtractReport {
                    done,
                    ending: Ending::Finished,
                    locked: Some(locked),
                };
            }
            Err(error) => Ending::Failed {
                name: archive
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                error: error.to_string(),
            },
        };
        return ExtractReport {
            done,
            ending,
            locked: None,
        };
    }
    ExtractReport {
        done,
        ending: Ending::Finished,
        locked: None,
    }
}
