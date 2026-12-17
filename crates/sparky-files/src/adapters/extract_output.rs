use std::io::{self, BufRead, BufReader};
use std::process::ChildStderr;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use crate::adapters::passphrase::Reading;

#[derive(Default)]
pub(super) struct Outcome {
    pub(super) complaint: Option<String>,
    pub(super) reading: Reading,
}

pub(super) fn read_lines(stderr: ChildStderr) -> Receiver<io::Result<String>> {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stderr).lines() {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    lines
}
