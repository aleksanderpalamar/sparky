use std::path::{Path, PathBuf};

use iced::Task;
use iced::keyboard::Key;
use iced::keyboard::key::Named;

use crate::app::keys::Answer;
use crate::app::message::{Message, OpenFileEvent};
use crate::app::popups::OpenFile;
use crate::app::state::{Files, Mode};
use crate::domain::appimage::is_appimage;
use crate::domain::application::{Opening, Remember};
use crate::domain::clip::Clip;
use crate::domain::open_habit::Habit;
use crate::i18n;
use crate::ports::chooser::Shown;

impl Files {
    pub(super) fn launch(&mut self, path: PathBuf) -> Task<Message> {
        if is_appimage(&path) {
            self.mode = Mode::ConfirmRunAppImage(path);
            return Task::none();
        }
        let kind = self.services.opener.kind(&path);
        match self.services.habits.recall(&kind) {
            Ok(Some(Habit::Open)) => self.open_directly(path),
            Ok(Some(Habit::Save)) => self.ask_copy_folder(path),
            Ok(None) => {
                self.ask_open_file(path);
                Task::none()
            }
            Err(error) => {
                self.ask_open_file(path);
                self.fail(error);
                Task::none()
            }
        }
    }

    pub fn open_file_event(&mut self, event: OpenFileEvent) -> Task<Message> {
        let Some(window) = self.open_file.as_mut() else {
            return Task::none();
        };
        match event {
            OpenFileEvent::Action(action) => window.action = action,
            OpenFileEvent::Application(id) if window.choices.find(&id).is_some() => {
                window.selected = Some(id);
                window.action = Habit::Open;
            }
            OpenFileEvent::Application(_) => {}
            OpenFileEvent::Remember(always) => window.remember = Remember::when(always),
            OpenFileEvent::Confirm => return self.confirm_open_file(),
        }
        Task::none()
    }

    pub(super) fn open_file_key(&mut self, key: &Key) -> Task<Message> {
        match key.as_ref() {
            Key::Named(Named::ArrowUp) => self.open_file_event(OpenFileEvent::Action(Habit::Open)),
            Key::Named(Named::ArrowDown) => {
                self.open_file_event(OpenFileEvent::Action(Habit::Save))
            }
            Key::Named(Named::Enter) => self.open_file_event(OpenFileEvent::Confirm),
            _ => Task::none(),
        }
    }

    pub fn copy_to_folder(&mut self, path: PathBuf, shown: Shown) -> Task<Message> {
        match shown {
            Shown::Chosen(outcome) => match outcome.paths.into_iter().next() {
                Some(into) => self.transfer(Clip::Copy(vec![path]), into),
                None => Task::none(),
            },
            Shown::Cancelled => Task::none(),
            Shown::Failed => {
                self.fail(i18n::text("extract-destination-failed"));
                Task::none()
            }
        }
    }

    pub(super) fn remember_habit(&mut self, path: &Path, habit: Habit) {
        let kind = self.services.opener.kind(path);
        if let Err(error) = self.services.habits.remember(&kind, habit) {
            self.fail(error);
        }
    }

    fn open_directly(&mut self, path: PathBuf) -> Task<Message> {
        match self.services.opener.open(&path) {
            Ok(Opening::NoApplication) => self.ask_open_file(path),
            Ok(Opening::Started) => self.inform(opening(&path)),
            Err(error) => self.fail(format!("{}: {error}", named(&path))),
        }
        Task::none()
    }

    fn ask_open_file(&mut self, path: PathBuf) {
        let choices = self.services.opener.applications(&path);
        let size = self.services.disk.properties(&path).ok();
        self.open_file = Some(OpenFile {
            size: size.map(|properties| properties.size),
            selected: choices.preferred.clone(),
            action: Habit::Open,
            remember: Remember::Once,
            choices,
            path,
        });
    }

    fn confirm_open_file(&mut self) -> Task<Message> {
        let Some(window) = self.open_file.take_if(|window| window.ready()) else {
            return Task::none();
        };
        let OpenFile {
            path,
            selected,
            action,
            remember,
            ..
        } = window;
        match (action, selected) {
            (Habit::Open, Some(id)) => match self.services.opener.open_with(&path, &id, remember) {
                Ok(()) => self.inform(opening(&path)),
                Err(error) => {
                    self.fail(format!("{}: {error}", named(&path)));
                    return Task::none();
                }
            },
            (Habit::Open, None) => return Task::none(),
            (Habit::Save, _) => {}
        }
        if remember == Remember::Always {
            self.remember_habit(&path, action);
        }
        match action {
            Habit::Open => Task::none(),
            Habit::Save => self.ask_copy_folder(path),
        }
    }

    pub(super) fn answer_run(&mut self, answer: Answer) {
        let Mode::ConfirmRunAppImage(path) = std::mem::replace(&mut self.mode, Mode::Browse) else {
            return;
        };
        if answer == Answer::No {
            return;
        }
        match self.services.opener.run(&path) {
            Ok(()) => self.inform(opening(&path)),
            Err(error) => self.fail(format!("{}: {error}", named(&path))),
        }
    }

    fn ask_copy_folder(&mut self, path: PathBuf) -> Task<Message> {
        self.ask_folder(
            i18n::text("save-copy-title"),
            i18n::text("save-copy-accept"),
            move |shown| Message::CopyFolder(path, shown),
        )
    }
}

fn opening(path: &Path) -> String {
    i18n::with("opening-file", "name", named(path))
}

fn named(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
