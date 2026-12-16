use std::collections::HashMap;
use std::sync::LazyLock;

use iced::widget::text::LineHeight;
use iced::widget::{container, svg};
use iced::{Color, Element};
use sparky_icons::catalog::all;

use crate::app::message::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symbol {
    Settings,
    Appearance,
    Applications,
    Startup,
    Keyboard,
    Display,
    Power,
    Clock,
    Region,
    Users,
    RemovableMedia,
    Themes,
    Network,
    Performance,
    Dock,
    About,
    Check,
    FoldOpen,
    FoldClosed,
    Dot,
}

impl Symbol {
    pub const ALL: [Symbol; 20] = [
        Symbol::Settings,
        Symbol::Appearance,
        Symbol::Applications,
        Symbol::Startup,
        Symbol::Keyboard,
        Symbol::Display,
        Symbol::Power,
        Symbol::Clock,
        Symbol::Region,
        Symbol::Users,
        Symbol::RemovableMedia,
        Symbol::Themes,
        Symbol::Network,
        Symbol::Performance,
        Symbol::Dock,
        Symbol::About,
        Symbol::Check,
        Symbol::FoldOpen,
        Symbol::FoldClosed,
        Symbol::Dot,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Symbol::Settings => "sparky-settings-symbolic",
            Symbol::Appearance => "sparky-appearance-symbolic",
            Symbol::Applications => "sparky-applications-symbolic",
            Symbol::Startup => "sparky-startup-symbolic",
            Symbol::Keyboard => "input-keyboard-symbolic",
            Symbol::Display => "video-display-symbolic",
            Symbol::Power => "system-shutdown-symbolic",
            Symbol::Clock => "document-open-recent-symbolic",
            Symbol::Region => "sparky-region-symbolic",
            Symbol::Users => "sparky-users-symbolic",
            Symbol::RemovableMedia => "drive-removable-media-symbolic",
            Symbol::Themes => "sparky-themes-symbolic",
            Symbol::Network => "network-wired-symbolic",
            Symbol::Performance => "sparky-performance-symbolic",
            Symbol::Dock => "sparky-dock-symbolic",
            Symbol::About => "sparky-about-symbolic",
            Symbol::Check => "sparky-check-symbolic",
            Symbol::FoldOpen => "sparky-fold-open-symbolic",
            Symbol::FoldClosed => "sparky-fold-closed-symbolic",
            Symbol::Dot => "sparky-dot-symbolic",
        }
    }
}

static HANDLES: LazyLock<HashMap<Symbol, svg::Handle>> = LazyLock::new(|| {
    let icons = all();
    Symbol::ALL
        .into_iter()
        .filter_map(|symbol| {
            let icon = icons.iter().find(|icon| icon.name == symbol.name())?;
            let drawing = icon.template.replace("@foreground@", "#ffffff");
            Some((symbol, svg::Handle::from_memory(drawing.into_bytes())))
        })
        .collect()
});

pub fn handle(symbol: Symbol) -> Option<svg::Handle> {
    HANDLES.get(&symbol).cloned()
}

pub fn icon<'a>(symbol: Symbol, size: f32, color: Color) -> Element<'a, Message> {
    let drawing = handle(symbol).map(|handle| {
        svg(handle)
            .width(size)
            .height(size)
            .style(move |_, _| svg::Style { color: Some(color) })
    });
    container(drawing)
        .width(size)
        .center_y(line_height(size))
        .into()
}

pub fn line_height(size: f32) -> f32 {
    LineHeight::default().to_absolute(size.into()).0
}
