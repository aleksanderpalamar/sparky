use std::path::PathBuf;

use iced::widget::{svg, text};
use iced::{Color, Element};

use crate::adapters::icons::Icons;
use crate::domain::tray::TrayIcon;
use crate::ui::style::FONT;

pub const NAME: &str = "sparky-agents-symbolic";
pub const GLYPH: &str = "󱚣";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picture {
    Vector(PathBuf),
    Glyph,
}

pub fn picture(found: Option<TrayIcon>) -> Picture {
    match found {
        Some(TrayIcon::Symbolic(path)) => Picture::Vector(path),
        _ => Picture::Glyph,
    }
}

pub fn view<'a, M: 'a>(color: Color, size: f32) -> Element<'a, M> {
    match picture(Icons::shared().resolve(NAME, None)) {
        Picture::Vector(path) => svg(sparky_ui::vector::handle(path))
            .width(size)
            .height(size)
            .style(move |_, _| svg::Style { color: Some(color) })
            .into(),
        Picture::Glyph => text(GLYPH).font(FONT).size(size).color(color).into(),
    }
}
