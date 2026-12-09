use std::path::PathBuf;

use iced::widget::{svg, text};
use iced::{Color, Element};
use sparky_theme::Skin;

use crate::adapters::icons::Icons;
use crate::domain::quota_alert::Alert;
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

pub fn tint(skin: &Skin, alert: Alert) -> Color {
    match alert {
        Alert::Normal => skin.foreground,
        Alert::Attention => halfway(skin.foreground, skin.urgent),
        Alert::Critical => skin.urgent,
    }
}

fn halfway(from: Color, to: Color) -> Color {
    let middle = |a: f32, b: f32| (a + b) / 2.0;
    Color {
        r: middle(from.r, to.r),
        g: middle(from.g, to.g),
        b: middle(from.b, to.b),
        a: middle(from.a, to.a),
    }
}
