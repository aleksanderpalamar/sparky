use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use gio::prelude::FileExt;
use sparky_xdg::applications::{installed_located, located_in};
use sparky_xdg::desktop_entry::DesktopEntry;

use super::xdg_open::terminal_command;
use crate::domain::exec::arguments;

pub struct AppLauncher {
    directories: Option<Vec<PathBuf>>,
    terminal: Vec<String>,
}

impl AppLauncher {
    pub fn from_env() -> Self {
        Self {
            directories: None,
            terminal: terminal_command(std::env::var("TERMINAL").ok().as_deref()),
        }
    }

    #[cfg(test)]
    pub fn new(directories: Vec<PathBuf>, terminal: Vec<String>) -> Self {
        Self {
            directories: Some(directories),
            terminal,
        }
    }

    pub fn launch(&self, id: &str, path: &Path) -> io::Result<()> {
        let command = self.command(id, path)?;
        let (program, arguments) = command.split_first().ok_or_else(unavailable)?;
        let mut child = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()?;
        thread::spawn(move || child.wait());
        Ok(())
    }

    pub fn command(&self, id: &str, path: &Path) -> io::Result<Vec<OsString>> {
        let entry = self.entry(id).ok_or_else(unavailable)?;
        let uri = gio::File::for_path(path).uri();
        let command = entry
            .exec
            .as_deref()
            .and_then(|exec| arguments(exec, path, &uri))
            .ok_or_else(unavailable)?;
        if !entry.terminal {
            return Ok(command);
        }
        let terminal = self.terminal.iter().map(OsString::from);
        Ok(terminal
            .chain(std::iter::once(OsString::from("-e")))
            .chain(command)
            .collect())
    }

    fn entry(&self, id: &str) -> Option<DesktopEntry> {
        let wanted = id.strip_suffix(".desktop").unwrap_or(id);
        self.directories
            .as_deref()
            .map_or_else(installed_located, located_in)
            .into_iter()
            .find(|(known, _, _)| known == wanted)
            .map(|(_, _, entry)| entry)
    }
}

pub fn unavailable() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        crate::i18n::text("application-unavailable"),
    )
}
