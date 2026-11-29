use crate::domain::context_label::label;
use crate::domain::preferences::Preference;
use crate::domain::tag_color::TagColor;
use crate::domain::typing::Typing;
use crate::domain::zoom::ZoomStep;

pub use crate::domain::context_row::{PALETTE_HEIGHT, Row, height};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    File,
    Archive,
    Folder,
    Background,
    Trashed,
    TrashBackground,
    Bookmark(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Open,
    OpenWith,
    Cut,
    Copy,
    MoveTo,
    CopyTo,
    Rename,
    Compress,
    Extract,
    Email,
    Trash,
    Delete,
    Properties,
    NewFolder,
    NewFile,
    Paste,
    SelectAll,
    Restore,
    RestoreAll,
    Tag(Option<TagColor>),
    RemoveBookmark,
    Back,
    Forward,
    EditLocation,
    OpenInNewTab,
    OpenInNewWindow,
    Zoom(ZoomStep),
    Toggle(Preference),
    OpenItemLocation,
    Typing(Typing),
    Gallery,
    Operations,
    ExtractTo,
    CopyPath,
    RenameBookmark,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Offer {
    pub clip: bool,
    pub entries: bool,
    pub back: bool,
    pub forward: bool,
    pub folders_first: bool,
    pub single_click: bool,
    pub searching: bool,
    pub typing: Typing,
    pub picture: bool,
    pub operations: bool,
}

pub fn entries(target: Target, offer: Offer) -> Vec<Row> {
    if let Target::Bookmark(_) = target {
        return vec![
            Row::Palette,
            item(Action::Tag(None), true),
            Row::Separator,
            item(Action::RenameBookmark, true),
            item(Action::RemoveBookmark, true),
        ];
    }
    if target == Target::Trashed {
        return vec![item(Action::Restore, true), item(Action::Properties, true)];
    }
    if target == Target::TrashBackground {
        let mut rows = travel(offer);
        rows.push(item(Action::RestoreAll, offer.entries));
        return rows;
    }
    if target == Target::Background {
        let mut rows = travel(offer);
        rows.extend(background(offer));
        return rows;
    }
    let mut rows = vec![
        item(Action::Open, true),
        item(Action::OpenWith, true),
        Row::Separator,
    ];
    if offer.picture && target == Target::File {
        rows.insert(1, item(Action::Gallery, true));
    }
    if offer.searching {
        rows.insert(2, item(Action::OpenItemLocation, true));
    }
    if target == Target::Folder {
        rows.splice(
            2..2,
            [Action::OpenInNewTab, Action::OpenInNewWindow].map(|action| item(action, true)),
        );
    }
    rows.extend(
        [
            Action::Cut,
            Action::Copy,
            Action::CopyPath,
            Action::MoveTo,
            Action::CopyTo,
        ]
        .map(|action| item(action, true)),
    );
    rows.push(Row::Separator);
    rows.extend([Action::Rename, Action::Compress].map(|action| item(action, true)));
    if target == Target::Archive {
        rows.extend([Action::Extract, Action::ExtractTo].map(|action| item(action, true)));
    }
    rows.push(item(
        Action::Email,
        matches!(target, Target::File | Target::Archive),
    ));
    rows.extend([Action::Trash, Action::Delete].map(|action| item(action, true)));
    rows.extend([Row::Separator, item(Action::Properties, true)]);
    rows
}

fn travel(offer: Offer) -> Vec<Row> {
    vec![
        item(Action::Back, offer.back),
        item(Action::Forward, offer.forward),
        item(Action::EditLocation, true),
        Row::Separator,
    ]
}

fn background(offer: Offer) -> Vec<Row> {
    vec![
        item(Action::NewFolder, true),
        item(Action::NewFile, true),
        item(Action::OpenWith, true),
        Row::Separator,
        item(Action::Paste, offer.clip),
        item(Action::SelectAll, offer.entries),
        item(Action::CopyPath, true),
        Row::Separator,
        item(Action::Operations, offer.operations),
        Row::Separator,
        item(Action::Zoom(ZoomStep::In), true),
        item(Action::Zoom(ZoomStep::Reset), true),
        item(Action::Zoom(ZoomStep::Out), true),
        Row::Separator,
        check(Preference::FoldersFirst, offer.folders_first),
        check(Preference::SingleClick, offer.single_click),
        Row::Separator,
        typing(Typing::Shortcuts, offer.typing),
        typing(Typing::Search, offer.typing),
        typing(Typing::Path, offer.typing),
        typing(Typing::Prefix, offer.typing),
        Row::Separator,
        item(Action::Properties, true),
    ]
}

fn item(action: Action, enabled: bool) -> Row {
    let (label, shortcut) = label(action);
    Row::Item {
        action,
        label,
        shortcut,
        enabled,
    }
}

fn check(preference: Preference, checked: bool) -> Row {
    let action = Action::Toggle(preference);
    Row::Check {
        action,
        label: label(action).0,
        checked,
    }
}

fn typing(mode: Typing, current: Typing) -> Row {
    let action = Action::Typing(mode);
    Row::Check {
        action,
        label: label(action).0,
        checked: mode == current,
    }
}
