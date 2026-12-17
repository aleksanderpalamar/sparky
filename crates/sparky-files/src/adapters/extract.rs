use std::collections::HashSet;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use rustix::process::{Pid, kill_process};
use tempfile::TempDir;

use crate::adapters::extract_output::{Outcome, read_lines};
use crate::adapters::extract_pace::{Run, settle, steer};
use crate::adapters::passphrase::{Reading, locked, refused, unreadable};
use crate::adapters::staged::rename_noreplace;
use crate::domain::archive::{Extraction, Placement, extractable, placement};
use crate::domain::naming::free_name;
use crate::domain::transfer::{Pace, Progress};
use crate::i18n;

const TOOL: &str = "bsdtar";
pub(super) const POLL: Duration = Duration::from_millis(100);
const ENTRY: &str = "x ";
const NO_PASSPHRASE: &str = "\u{1}sparky-files-sem-senha";

enum Followed {
    Finished(Outcome),
    Locked,
    Cancelled,
}

pub fn extract(
    archive: &Path,
    into: &Path,
    passphrase: Option<&str>,
    advance: &mut dyn FnMut(Progress) -> Pace,
) -> io::Result<Extraction> {
    let passphrase = passphrase.unwrap_or(NO_PASSPHRASE);
    let Some(names) = list(archive, passphrase)? else {
        return Ok(Extraction::Locked);
    };
    let mut progress = Progress {
        items_total: names.len(),
        ..Progress::default()
    };
    if !settle(advance, progress) {
        return Ok(Extraction::Cancelled);
    }
    let staging = tempfile::Builder::new()
        .prefix(".sparky-files-")
        .tempdir_in(into)?;
    let mut child = Command::new(TOOL)
        .arg("-xvf")
        .arg(archive)
        .arg("-C")
        .arg(staging.path())
        .arg("--passphrase")
        .arg(passphrase)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    let outcome = match follow(
        &mut child,
        &names.into_iter().collect(),
        &mut progress,
        advance,
    )? {
        Followed::Finished(outcome) => outcome,
        Followed::Locked => return Ok(abandon(&mut child, Extraction::Locked)),
        Followed::Cancelled => return Ok(abandon(&mut child, Extraction::Cancelled)),
    };
    if !child.wait()?.success() {
        if refused(outcome.reading, archive) {
            return Ok(Extraction::Locked);
        }
        return Err(io::Error::other(
            outcome
                .complaint
                .unwrap_or_else(|| i18n::text("extract-failed")),
        ));
    }
    if !settle(advance, progress) {
        return Ok(Extraction::Cancelled);
    }
    place(staging, into, &stem(archive)).map(Extraction::Done)
}

fn abandon(child: &mut Child, ending: Extraction) -> Extraction {
    let _ = child.kill();
    let _ = child.wait();
    ending
}

fn list(archive: &Path, passphrase: &str) -> io::Result<Option<Vec<String>>> {
    let listed = Command::new(TOOL)
        .arg("-tf")
        .arg(archive)
        .arg("--passphrase")
        .arg(passphrase)
        .stdin(Stdio::null())
        .output()?;
    if !listed.status.success() {
        if locked(&String::from_utf8_lossy(&listed.stderr)) {
            return Ok(None);
        }
        return Err(io::Error::other(i18n::text("extract-failed")));
    }
    let names = String::from_utf8_lossy(&listed.stdout);
    Ok(Some(
        names
            .lines()
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect(),
    ))
}

fn follow(
    child: &mut Child,
    names: &HashSet<String>,
    progress: &mut Progress,
    advance: &mut dyn FnMut(Progress) -> Pace,
) -> io::Result<Followed> {
    let Some(stderr) = child.stderr.take() else {
        return Ok(Followed::Finished(Outcome::default()));
    };
    let lines = read_lines(stderr);
    let mut outcome = Outcome::default();
    let mut run = Run::Running;
    loop {
        match lines.recv_timeout(POLL) {
            Ok(line) => {
                let line = line?;
                let listed = line
                    .strip_prefix(ENTRY)
                    .is_some_and(|name| names.contains(name));
                if !listed && locked(&line) {
                    return Ok(Followed::Locked);
                }
                if !line.starts_with(ENTRY) {
                    outcome.complaint = Some(line);
                    continue;
                }
                if !listed && unreadable(&line) {
                    outcome.reading = Reading::Suspect;
                }
                progress.items_done += 1;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(Followed::Finished(outcome)),
        }
        let pace = advance(*progress);
        if pace == Pace::Stop {
            return Ok(Followed::Cancelled);
        }
        let (next, signal) = steer(run, pace);
        if let Some(signal) = signal {
            let _ = kill_process(Pid::from_child(child), signal);
        }
        run = next;
    }
}

fn place(staging: TempDir, into: &Path, stem: &str) -> io::Result<PathBuf> {
    let tops: Vec<_> = fs::read_dir(staging.path())?
        .filter_map(Result::ok)
        .map(|item| item.file_name())
        .collect();
    match placement(tops) {
        Placement::Single(name) => {
            let target = free(into, &name.to_string_lossy());
            rename_noreplace(&staging.path().join(&name), &target)?;
            Ok(target)
        }
        Placement::Folder => {
            let target = free(into, stem);
            fs::set_permissions(staging.path(), Permissions::from_mode(0o755))?;
            rename_noreplace(staging.path(), &target)?;
            let _ = staging.keep();
            Ok(target)
        }
    }
}

fn free(into: &Path, name: &str) -> PathBuf {
    into.join(free_name(name, |candidate| {
        into.join(candidate).symlink_metadata().is_ok()
    }))
}

fn stem(archive: &Path) -> String {
    let name = archive
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    extractable(&name).unwrap_or(&name).to_owned()
}
