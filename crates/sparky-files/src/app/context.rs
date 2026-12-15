use std::path::PathBuf;

use iced::Task;
use sparky_ui::prompt;

use crate::app::message::Message;
use crate::app::state::{ContextMenu, Files, Mode};
use crate::domain::archive::extractable;
use crate::domain::clip::Clip;
use crate::domain::context::{self, Action, Offer, Row, Target};
use crate::domain::entry::Kind;
use crate::domain::preferences::Preference;
use crate::i18n;

pub fn entry(files: &mut Files, index: usize) {
    if files.mode != Mode::Browse {
        return;
    }
    let Some(selected) = files.listing.get(index).cloned() else {
        return;
    };
    if !files.listing.is_marked(&selected) {
        files.listing.clear_marks();
    }
    files.listing.select(index);
    files.context = Some(ContextMenu {
        target: if files.in_trash() {
            Target::Trashed
        } else if selected.is_directory() {
            Target::Folder
        } else if extractable(&selected.name).is_some() {
            Target::Archive
        } else {
            Target::File
        },
        name: Some(selected.name),
        point: files.pointer,
    });
}

pub fn background(files: &mut Files) {
    if files.mode != Mode::Browse {
        return;
    }
    files.context = Some(ContextMenu {
        target: if files.in_trash() {
            Target::TrashBackground
        } else {
            Target::Background
        },
        name: None,
        point: files.pointer,
    });
}

pub fn dismiss(files: &mut Files) {
    files.context = None;
    files.details = None;
    files.open_with = None;
    files.open_file = None;
    files.stop_measure();
}

pub fn is_open(files: &Files) -> bool {
    files.context.is_some()
        || files.details.is_some()
        || files.open_with.is_some()
        || files.open_file.is_some()
        || files.operations
}

pub fn choose(files: &mut Files, action: Action) -> Task<Message> {
    let Some(menu) = files.context.take() else {
        return Task::none();
    };
    if !offered(files, menu.target, action) || files.blocks_action_in_search(action) {
        return Task::none();
    }
    if let Target::Bookmark(index) = menu.target {
        files.bookmark_action(index, action);
        return match files.mode {
            Mode::BookmarkLabel(_) => prompt::focus(),
            _ => Task::none(),
        };
    }
    let path = menu
        .name
        .map_or_else(|| files.location.clone(), |name| files.location.join(name));
    run(files, action, path)
}

impl Files {
    pub fn menu_rows(&self, target: Target) -> Vec<Row> {
        let entries = if target == Target::TrashBackground {
            self.listing.total_len() > 0
        } else {
            !self.listing.is_empty()
        };
        let offer = Offer {
            clip: self.clip.is_some(),
            entries,
            back: self.history.previous().is_some(),
            forward: self.history.next().is_some(),
            folders_first: self.preferences().is_on(Preference::FoldersFirst),
            single_click: self.preferences().is_on(Preference::SingleClick),
            show_recents: self.preferences().is_on(Preference::ShowRecents),
            searching: self.search.is_some(),
            typing: self.typing,
            picture: self.picture_selected(),
            operations: self.busy() || !self.finished.is_empty(),
        };
        context::entries(target, offer)
    }
}

fn offered(files: &Files, target: Target, action: Action) -> bool {
    files
        .menu_rows(target)
        .into_iter()
        .any(|row| row.offers(action))
}

fn run(files: &mut Files, action: Action, path: PathBuf) -> Task<Message> {
    match action {
        Action::Rename => return files.start_rename(),
        Action::EditLocation => return files.begin_location(),
        Action::NewFolder => return prompt::select(files.begin_new(Kind::Directory)),
        Action::NewFile => return prompt::select(files.begin_new(Kind::File)),
        Action::MoveTo => return destination(files, Clip::Cut),
        Action::CopyTo => return destination(files, Clip::Copy),
        Action::Compress => {
            let paths = files.chosen_paths();
            return files
                .begin_archive(paths)
                .map_or_else(Task::none, prompt::select);
        }
        Action::Extract => return files.extract(),
        Action::ExtractTo => return files.begin_extract_to(),
        Action::Open => return files.open_selected(),
        Action::OpenInNewTab => files.open_in_new_tabs(),
        Action::OpenTerminal => files.open_terminal(path),
        Action::Zoom(step) => files.zoom(step),
        Action::Toggle(preference) => files.toggle(preference),
        Action::OpenItemLocation => files.reveal(&[path]),
        Action::Gallery => return files.open_gallery(),
        Action::Operations => files.operations = true,
        Action::Typing(typing) => files.set_typing(typing),
        Action::OpenInNewWindow => files.open_in_new_windows(),
        Action::OpenWith => return files.begin_open_with(path),
        Action::Cut => files.cut(),
        Action::Copy => files.copy(),
        Action::CopyPath if path == files.location => files.copy_path_of(path),
        Action::CopyPath => files.copy_path(),
        Action::Email => email(files),
        Action::Trash => files.ask_trash(),
        Action::Delete => files.ask_delete(),
        Action::Properties if path == files.location => return files.properties_of(path),
        Action::Properties => return files.show_properties(),
        Action::Paste => return files.paste(),
        Action::SelectAll => files.listing.select_all(),
        Action::Restore => files.restore_selected(),
        Action::RestoreAll => files.restore_all(),
        Action::Back => return files.back(),
        Action::Forward => return files.forward(),
        Action::Tag(_) | Action::RemoveBookmark | Action::RenameBookmark => {}
    }
    Task::none()
}

fn destination(files: &mut Files, clip: fn(Vec<PathBuf>) -> Clip) -> Task<Message> {
    files.begin_destination(clip(files.chosen_paths()));
    prompt::focus()
}

fn email(files: &mut Files) {
    let paths = files.chosen_paths();
    let folder = paths
        .iter()
        .map(|path| files.services.disk.properties(path))
        .try_fold(false, |folder, details| {
            details.map(|details| folder || details.kind == Kind::Directory)
        });
    let result = match folder {
        Ok(true) => {
            files.fail(i18n::text("compress-before-mail"));
            return;
        }
        Ok(false) => files.services.opener.email(&paths),
        Err(error) => Err(error),
    };
    if let Err(error) = result {
        files.fail(error);
    }
}
