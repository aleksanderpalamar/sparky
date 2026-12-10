use iced::widget::{svg, text};
use iced::{Color, Element};

use crate::adapters::icons::Icons;
use crate::domain::tray::TrayIcon;
use crate::ui::style::{FONT, ICON_SIZE};

pub fn picture<'a, M: 'a>(name: &str, color: Color, glyph: &'static str) -> Element<'a, M> {
    match Icons::shared().resolve(name, None) {
        Some(TrayIcon::Symbolic(path)) => svg(sparky_ui::vector::handle(path))
            .width(ICON_SIZE)
            .height(ICON_SIZE)
            .style(move |_, _| svg::Style { color: Some(color) })
            .into(),
        _ => text(glyph).font(FONT).size(ICON_SIZE).color(color).into(),
    }
}
