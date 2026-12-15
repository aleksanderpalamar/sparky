use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use gio::prelude::{AppInfoExt, FileExt};
use sparky_xdg::applications::{Located, installed_located, located_in};
use sparky_xdg::desktop_entry::locale_from_env;

use super::xdg_open::terminal_command;
use crate::domain::exec::{Fields, arguments};

#[derive(Debug, PartialEq, Eq)]
pub enum Launch {
    Command {
        words: Vec<OsString>,
        folder: Option<PathBuf>,
    },
    Activation,
}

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
        match self.plan(id, path)? {
            Launch::Command { words, folder } => start(&words, folder.as_deref()),
            Launch::Activation => activate(id, path),
        }
    }

    pub fn plan(&self, id: &str, path: &Path) -> io::Result<Launch> {
        let (_, location, entry) = self.located(id).ok_or_else(unavailable)?;
        let Some(exec) = entry.exec.as_deref() else {
            return match entry.dbus_activatable {
                true => Ok(Launch::Activation),
                false => Err(unavailable()),
            };
        };
        let fields = Fields {
            path,
            uri: &gio::File::for_path(path).uri(),
            name: entry.name.get(&locale_from_env()).unwrap_or_default(),
            icon: entry.icon.as_deref().filter(|icon| !icon.is_empty()),
            location: &location,
        };
        let command = arguments(exec, &fields).ok_or_else(unavailable)?;
        Ok(Launch::Command {
            words: self.wrapped(command, entry.terminal),
            folder: entry.path.map(PathBuf::from),
        })
    }

    pub fn activatable(&self) -> BTreeSet<String> {
        self.entries()
            .into_iter()
            .filter(|(_, _, entry)| entry.exec.is_none() && entry.dbus_activatable)
            .map(|(id, _, _)| format!("{id}.desktop"))
            .collect()
    }

    fn wrapped(&self, command: Vec<OsString>, terminal: bool) -> Vec<OsString> {
        if !terminal {
            return command;
        }
        self.terminal
            .iter()
            .map(OsString::from)
            .chain(std::iter::once(OsString::from("-e")))
            .chain(command)
            .collect()
    }

    fn located(&self, id: &str) -> Option<Located> {
        let wanted = id.strip_suffix(".desktop").unwrap_or(id);
        self.entries()
            .into_iter()
            .find(|(known, _, _)| known == wanted)
    }

    fn entries(&self) -> Vec<Located> {
        self.directories
            .as_deref()
            .map_or_else(installed_located, located_in)
    }
}

fn start(words: &[OsString], folder: Option<&Path>) -> io::Result<()> {
    let (program, arguments) = words.split_first().ok_or_else(unavailable)?;
    let mut command = Command::new(program);
    if let Some(folder) = folder {
        command.current_dir(folder);
    }
    let mut child = command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;
    thread::spawn(move || child.wait());
    Ok(())
}

fn activate(id: &str, path: &Path) -> io::Result<()> {
    let uri = gio::File::for_path(path).uri();
    registered(id)?
        .launch_uris(&[uri.as_str()], None::<&gio::AppLaunchContext>)
        .map_err(io::Error::other)
}

pub fn registered(id: &str) -> io::Result<gio::AppInfo> {
    gio::AppInfo::all()
        .into_iter()
        .find(|app| app.id().as_deref() == Some(id))
        .ok_or_else(unavailable)
}

pub fn unavailable() -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        crate::i18n::text("application-unavailable"),
    )
}
