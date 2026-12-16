use std::path::PathBuf;

use iced::Point;

use crate::domain::application::{AppChoices, Remember};
use crate::domain::context::Target;
use crate::domain::open_habit::Habit;

#[derive(Debug, Clone, PartialEq)]
pub struct ContextMenu {
    pub target: Target,
    pub name: Option<String>,
    pub point: Point,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenWith {
    pub path: PathBuf,
    pub choices: AppChoices,
    pub query: String,
    pub selected: Option<String>,
    pub remember: Remember,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFile {
    pub path: PathBuf,
    pub size: Option<u64>,
    pub choices: AppChoices,
    pub selected: Option<String>,
    pub action: Habit,
    pub remember: Remember,
}

impl OpenFile {
    pub fn ready(&self) -> bool {
        self.action == Habit::Save || self.selected.is_some()
    }
}
