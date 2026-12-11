use iced::widget::{Column, container, mouse_area, row, text};
use iced::{Alignment, Element, Length};
use sparky_ui::wheel;

use crate::app::message::Message;
use crate::app::state::Settings;
use crate::domain::shortcut_catalog::{Keys, Line, Shortcut, catalog, lines};
use crate::view::kit::rows::{caption, cell};
use crate::view::kit::tokens::{size, space};
use crate::view::style::{KEYS_WIDTH, LINE_HEIGHT};

pub fn view(settings: &Settings) -> Element<'_, Message> {
    let entries = catalog();
    let lines = lines(&entries);
    let shown: Vec<Element<'_, Message>> = settings
        .list
        .range(lines.len())
        .filter_map(|index| lines.get(index))
        .filter_map(|line| match line {
            Line::Header(category) => Some(caption(
                settings.context.skin,
                &crate::i18n::text(category.label()),
            )),
            Line::Entry(index) => entries
                .get(*index)
                .map(|entry| shortcut(settings, *index, entry)),
        })
        .collect();
    mouse_area(
        Column::with_children(shown)
            .spacing(space::XXS)
            .width(Length::Fill),
    )
    .on_scroll(|delta| Message::Scrolled(wheel::rows(delta, LINE_HEIGHT)))
    .into()
}

fn shortcut<'a>(settings: &'a Settings, index: usize, entry: &Shortcut) -> Element<'a, Message> {
    let skin = settings.context.skin;
    let line = row![
        text(keys(&entry.keys))
            .size(size::BODY)
            .color(skin.accent)
            .width(KEYS_WIDTH),
        text(label(entry)).size(size::BODY).width(Length::Fill),
    ]
    .spacing(space::XXL)
    .align_y(Alignment::Center);
    let padded = container(line)
        .height(space::ROW_HEIGHT)
        .padding([0.0, space::LG])
        .align_y(Alignment::Center)
        .into();
    cell(skin, settings.focus == index, padded)
}

fn keys(keys: &Keys) -> String {
    match keys {
        Keys::Plain(keys) => (*keys).to_owned(),
        Keys::Arrows(prefix) => crate::i18n::with("shortcut-keys-arrows", "prefix", prefix),
    }
}

fn label(entry: &Shortcut) -> String {
    match entry.value {
        Some(value) => crate::i18n::with(entry.label, "value", &value.to_string()),
        None => crate::i18n::text(entry.label),
    }
}
