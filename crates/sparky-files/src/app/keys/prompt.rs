use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use crate::app::keys::Command;
use crate::domain::transfer::{Conflict, Decision};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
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

pub fn conflict(key: &Key, modifiers: Modifiers) -> Option<Decision> {
    let (choice, rest) = match key.as_ref() {
        Key::Named(Named::Enter) => (Conflict::KeepBoth, modifiers.shift()),
        Key::Character("m") => (Conflict::KeepBoth, false),
        Key::Character("M") => (Conflict::KeepBoth, true),
        Key::Character("s") => (Conflict::Replace, false),
        Key::Character("S") => (Conflict::Replace, true),
        Key::Character("p") => (Conflict::Skip, false),
        Key::Character("P") => (Conflict::Skip, true),
        _ => return None,
    };
    Some(Decision { choice, rest })
}
