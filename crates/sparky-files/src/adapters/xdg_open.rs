use gio::prelude::*;
use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;

use crate::adapters::app_icons::AppIcons;
use crate::adapters::app_launch::{AppLauncher, registered};
use crate::domain::application::{AppChoices, Opening, Remember};
use crate::ports::Opener;

pub struct XdgOpen;

impl Opener for XdgOpen {
    fn kind(&self, path: &Path) -> String {
        content_type(path)
    }

    fn open(&self, path: &Path) -> io::Result<Opening> {
        let preferred = gio::AppInfo::default_for_type(&content_type(path), false);
        match preferred.and_then(|app| app.id()) {
            Some(id) => AppLauncher::from_env()
                .launch(&id, path)
                .map(|()| Opening::Started),
            None => Ok(Opening::NoApplication),
        }
    }

    fn applications(&self, path: &Path) -> AppChoices {
        let kind = content_type(path);
        let icons = AppIcons::current();
        let activatable = AppLauncher::from_env().activatable();
        let usable = |app: &gio::AppInfo| {
            app.should_show() && (can_open_local(app) || activated(app, &activatable))
        };
        let preferred = gio::AppInfo::default_for_type(&kind, false).filter(usable);
        let mut recommended: Vec<gio::AppInfo> = preferred
            .clone()
            .into_iter()
            .chain(gio::AppInfo::recommended_for_type(&kind))
            .filter(usable)
            .collect();
        dedup(&mut recommended);
        let mut others: Vec<gio::AppInfo> = gio::AppInfo::all()
            .into_iter()
            .filter(usable)
            .filter(|app| !recommended.iter().any(|known| known.id() == app.id()))
            .collect();
        dedup(&mut others);
        others.sort_by_key(|app| app.name().to_lowercase());
        AppChoices {
            kind: gio::content_type_get_description(&kind).to_string(),
            preferred: preferred.and_then(|app| app.id()).map(|id| id.to_string()),
            recommended: recommended
                .iter()
                .filter_map(|app| icons.describe(app))
                .collect(),
            others: others
                .iter()
                .filter_map(|app| icons.describe(app))
                .collect(),
        }
    }

    fn open_with(&self, path: &Path, id: &str, remember: Remember) -> io::Result<()> {
        if remember == Remember::Always {
            registered(id)?
                .set_as_default_for_type(&content_type(path))
                .map_err(io::Error::other)?;
        }
        AppLauncher::from_env().launch(id, path)
    }

    fn run(&self, program: &Path) -> io::Result<()> {
        crate::adapters::executable::run(program)
    }

    fn new_window(&self, folder: &Path) -> io::Result<()> {
        let mut child = Command::new(std::env::current_exe()?)
            .arg(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        thread::spawn(move || child.wait());
        Ok(())
    }

    fn open_terminal(&self, folder: &Path) -> io::Result<()> {
        let terminal = terminal_command(std::env::var("TERMINAL").ok().as_deref());
        let (program, arguments) = terminal.split_first().ok_or(io::ErrorKind::NotFound)?;
        let mut child = Command::new(program)
            .args(arguments)
            .current_dir(folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        thread::spawn(move || child.wait());
        Ok(())
    }

    fn email(&self, paths: &[PathBuf]) -> io::Result<()> {
        let mut command = Command::new("xdg-email");
        for path in paths {
            command.arg("--attach").arg(path);
        }
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        thread::spawn(move || child.wait());
        Ok(())
    }
}

fn can_open_local(app: &gio::AppInfo) -> bool {
    app.supports_files() || app.supports_uris()
}

fn activated(app: &gio::AppInfo, activatable: &BTreeSet<String>) -> bool {
    app.id().is_some_and(|id| activatable.contains(id.as_str()))
}

fn content_type(path: &Path) -> String {
    if path.is_dir() {
        return "inode/directory".to_owned();
    }
    gio::File::for_path(path)
        .query_info(
            gio::FILE_ATTRIBUTE_STANDARD_CONTENT_TYPE,
            gio::FileQueryInfoFlags::NONE,
            None::<&gio::Cancellable>,
        )
        .ok()
        .and_then(|info| info.content_type())
        .map(|kind| kind.to_string())
        .unwrap_or_else(|| gio::content_type_guess(Some(path), None).0.to_string())
}

fn dedup(apps: &mut Vec<gio::AppInfo>) {
    let mut seen = BTreeSet::new();
    apps.retain(|app| seen.insert(app.id().map(|id| id.to_string())));
}

pub fn terminal_command(configured: Option<&str>) -> Vec<String> {
    let words: Vec<String> = configured
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    match words.is_empty() {
        true => vec!["sparky-terminal".to_owned()],
        false => words,
    }
}

#[cfg(test)]
mod terminal_tests {
    use super::terminal_command;

    #[test]
    fn usa_o_terminal_da_sessao_ou_o_do_sparky() {
        assert_eq!(terminal_command(None), ["sparky-terminal"]);
        assert_eq!(terminal_command(Some("  ")), ["sparky-terminal"]);
        assert_eq!(
            terminal_command(Some("kitty --single-instance")),
            ["kitty", "--single-instance"]
        );
    }
}

#[cfg(test)]
mod tests {
    use super::content_type;

    #[test]
    fn ini_com_texto_e_reconhecido_pelo_conteudo_como_texto() {
        let Ok(dir) = tempfile::tempdir() else {
            panic!("sem pasta temporária")
        };
        let ini = dir.path().join("neuralfx.ini");
        assert!(std::fs::write(&ini, "[Geral]\nbrilho=0.8\n").is_ok());
        assert_eq!(content_type(&ini), "text/plain");
        assert_eq!(content_type(dir.path()), "inode/directory");
    }
}
