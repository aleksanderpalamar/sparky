use std::process::{Command, Stdio};

use crate::ports::Painter;

const PROGRAM: &str = "sparky-icons";

pub struct IconsProgram;

impl Painter for IconsProgram {
    fn paint(&self) -> Result<(), String> {
        let status = Command::new(PROGRAM)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .map_err(|error| format!("{PROGRAM}: {error}"))?;
        match status.success() {
            true => Ok(()),
            false => Err(format!("{PROGRAM}: {status}")),
        }
    }
}
