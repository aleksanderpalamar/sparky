use crate::domain::grid::ViewMode;
use crate::domain::transfer::Conflict;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    Down,
    Up,
    Left,
    Right,
    PageDown,
    PageUp,
    First,
    Last,
    Open,
    Parent,
    Home,
    Place(usize),
    ToggleHidden,
    Filter,
    Mark,
    Copy,
    Cut,
    Paste,
    Rename,
    Create,
    NewFolder,
    SelectAll,
    Properties,
    Trash,
    Delete,
    SortNext,
    Extract,
    Search,
    NewTab,
    CloseTab,
    NextTab,
    PreviousTab,
    SortReverse,
    Undo,
    Refresh,
    Quit,
    View(ViewMode),
    Volume(usize),
    UnmountCurrent,
    Bookmark,
    Back,
    Forward,
    EditLocation,
    Complete(bool),
    OpenInNewTab,
    OpenInNewWindow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

pub fn browse(key: &Key, modifiers: Modifiers) -> Option<Command> {
    match key.as_ref() {
        Key::Named(named) => named_command(named, modifiers),
        Key::Character(text) if modifiers.alt() => volume_command(text),
        Key::Character(text) if modifiers.control() => control_command(text, modifiers),
        Key::Character(text) => letter_command(text),
        Key::Unidentified => None,
    }
}

pub fn filtering(key: &Key) -> Option<Command> {
    match key.as_ref() {
        Key::Named(Named::ArrowDown) => Some(Command::Down),
        Key::Named(Named::ArrowUp) => Some(Command::Up),
        Key::Named(Named::PageDown) => Some(Command::PageDown),
        Key::Named(Named::PageUp) => Some(Command::PageUp),
        _ => None,
    }
}

pub fn locating(key: &Key, modifiers: Modifiers) -> Option<Command> {
    match key.as_ref() {
        Key::Named(Named::Tab) => Some(Command::Complete(!modifiers.shift())),
        _ => None,
    }
}

pub fn confirm(key: &Key) -> Option<Answer> {
    match key.as_ref() {
        Key::Named(Named::Enter) => Some(Answer::Yes),
        Key::Character("s" | "S" | "y" | "Y") => Some(Answer::Yes),
        Key::Character("n" | "N") => Some(Answer::No),
        _ => None,
    }
}

pub fn conflict(key: &Key) -> Option<Conflict> {
    match key.as_ref() {
        Key::Named(Named::Enter) | Key::Character("m" | "M") => Some(Conflict::KeepBoth),
        Key::Character("s" | "S") => Some(Conflict::Replace),
        Key::Character("p" | "P") => Some(Conflict::Skip),
        _ => None,
    }
}

fn named_command(named: Named, modifiers: Modifiers) -> Option<Command> {
    match named {
        Named::ArrowUp if modifiers.alt() => Some(Command::Parent),
        Named::ArrowLeft if modifiers.alt() => Some(Command::Back),
        Named::ArrowRight if modifiers.alt() => Some(Command::Forward),
        Named::Home if modifiers.alt() => Some(Command::Home),
        Named::Enter if modifiers.alt() => Some(Command::Properties),
        Named::Enter if modifiers.control() => Some(Command::OpenInNewTab),
        Named::Enter if modifiers.shift() => Some(Command::OpenInNewWindow),
        Named::Tab if modifiers.control() && modifiers.shift() => Some(Command::PreviousTab),
        Named::Tab if modifiers.control() => Some(Command::NextTab),
        Named::PageDown if modifiers.control() => Some(Command::NextTab),
        Named::PageUp if modifiers.control() => Some(Command::PreviousTab),
        Named::ArrowDown => Some(Command::Down),
        Named::ArrowUp => Some(Command::Up),
        Named::PageDown => Some(Command::PageDown),
        Named::PageUp => Some(Command::PageUp),
        Named::Home => Some(Command::First),
        Named::End => Some(Command::Last),
        Named::Enter => Some(Command::Open),
        Named::ArrowRight => Some(Command::Right),
        Named::ArrowLeft => Some(Command::Left),
        Named::Backspace => Some(Command::Parent),
        Named::Space => Some(Command::Mark),
        Named::F2 => Some(Command::Rename),
        Named::F5 => Some(Command::Refresh),
        Named::Delete if modifiers.shift() => Some(Command::Delete),
        Named::Delete => Some(Command::Trash),
        _ => None,
    }
}

fn control_command(text: &str, modifiers: Modifiers) -> Option<Command> {
    match text.to_lowercase().as_str() {
        "n" if modifiers.shift() => Some(Command::NewFolder),
        "a" => Some(Command::SelectAll),
        "f" => Some(Command::Search),
        "t" => Some(Command::NewTab),
        "w" => Some(Command::CloseTab),
        "c" => Some(Command::Copy),
        "x" => Some(Command::Cut),
        "v" => Some(Command::Paste),
        "h" => Some(Command::ToggleHidden),
        "r" => Some(Command::Refresh),
        "d" => Some(Command::Bookmark),
        "u" => Some(Command::PageUp),
        "q" => Some(Command::Quit),
        "z" => Some(Command::Undo),
        "l" => Some(Command::EditLocation),
        "1" => Some(Command::View(ViewMode::Grid)),
        "2" => Some(Command::View(ViewMode::List)),
        _ => None,
    }
}

fn volume_command(text: &str) -> Option<Command> {
    if text.eq_ignore_ascii_case("u") {
        return Some(Command::UnmountCurrent);
    }
    let Command::Place(index) = place(text)? else {
        return None;
    };
    Some(Command::Volume(index))
}

fn letter_command(text: &str) -> Option<Command> {
    match text {
        "j" => Some(Command::Down),
        "k" => Some(Command::Up),
        "l" => Some(Command::Open),
        "h" => Some(Command::Parent),
        "g" => Some(Command::First),
        "G" => Some(Command::Last),
        "~" => Some(Command::Home),
        "." => Some(Command::ToggleHidden),
        "/" => Some(Command::Filter),
        "y" => Some(Command::Copy),
        "x" => Some(Command::Cut),
        "p" => Some(Command::Paste),
        "r" => Some(Command::Rename),
        "a" => Some(Command::Create),
        "d" => Some(Command::Trash),
        "e" => Some(Command::Extract),
        "s" => Some(Command::SortNext),
        "S" => Some(Command::SortReverse),
        "q" => Some(Command::Quit),
        digit => place(digit),
    }
}

fn place(text: &str) -> Option<Command> {
    let digit = text.parse::<usize>().ok()?;
    (1..=9).contains(&digit).then(|| Command::Place(digit - 1))
}
