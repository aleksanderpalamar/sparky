use std::collections::HashMap;

use iced::Point;
use iced_layershell::to_layer_message;

use crate::domain::grid::{Move, Window};
use crate::domain::icon::Picture;
use crate::domain::shelf::Shelf;

#[to_layer_message]
#[derive(Debug, Clone)]
pub enum Message {
    Palette(sparky_theme::Palette),
    Icons(HashMap<String, Picture>),
    Typed(String),
    TypeAhead(String),
    Submit,
    Move(Move),
    NextShelf(isize),
    ShowShelf(Shelf),
    Hover(usize),
    Pick(usize),
    Scrolled(Window),
    Pointer(Point),
    AppMenu(String),
    GroupMenu(usize),
    MenuKey,
    Choose(usize),
    MenuScrolled(f32),
    AddGroup,
    Named(String),
    ConfirmName,
    Dismiss,
    Inside,
    Outside,
    Close,
    Gone,
}
