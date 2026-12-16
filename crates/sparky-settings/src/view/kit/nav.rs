use iced::widget::{Column, button, container, row, text};
use iced::{Alignment, Element, Length};
use sparky_theme::Skin;

use super::controls::centered;
use super::icon::{Symbol, icon};
use super::look::{selectable, surface};
use super::tokens::{GLYPH_WIDTH, SIDEBAR_WIDTH, size, space};
use crate::app::message::Message;
use crate::domain::section::Section;

pub fn sidebar<'a>(skin: Skin, current: Section) -> Element<'a, Message> {
    let items = Section::ALL
        .iter()
        .map(|section| item(skin, *section, *section == current));
    container(
        Column::with_children(items)
            .spacing(space::XXS)
            .padding(space::LG),
    )
    .width(SIDEBAR_WIDTH)
    .height(Length::Fill)
    .style(move |_| surface(skin.lighter_background))
    .into()
}

fn item<'a>(skin: Skin, section: Section, selected: bool) -> Element<'a, Message> {
    let line = row![
        container(icon(symbol(section), size::ICON, skin.foreground)).width(GLYPH_WIDTH),
        text(section.label())
            .size(size::BODY)
            .color(skin.foreground),
    ]
    .spacing(space::LG)
    .align_y(Alignment::Center);
    button(centered(line))
        .width(Length::Fill)
        .height(space::ROW_HEIGHT)
        .padding([0.0, space::LG])
        .on_press(Message::Section(section))
        .style(selectable(skin, selected))
        .into()
}

pub const fn symbol(section: Section) -> Symbol {
    match section {
        Section::Appearance => Symbol::Appearance,
        Section::Apps => Symbol::Applications,
        Section::Autostart => Symbol::Startup,
        Section::Shortcuts => Symbol::Keyboard,
        Section::Monitors => Symbol::Display,
        Section::Power => Symbol::Power,
        Section::DateTime => Symbol::Clock,
        Section::Region => Symbol::Region,
        Section::Users => Symbol::Users,
        Section::Media => Symbol::RemovableMedia,
        Section::Themes => Symbol::Themes,
        Section::Network => Symbol::Network,
        Section::Performance => Symbol::Performance,
        Section::Dock => Symbol::Dock,
        Section::About => Symbol::About,
    }
}
