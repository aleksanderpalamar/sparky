use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Column, Row, Space, column, container, mouse_area, text};
use iced::{Element, Length};

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::drop::DropTarget;
use crate::domain::entry::Entry;
use crate::domain::preferences::Click;
use crate::i18n;
use crate::view::icon::entry_icon;
use crate::view::style::metrics;
use sparky_ui::style::{self, Highlight, PADDING, SPACING, TEXT_SIZE};

pub fn grid(files: &Files) -> Element<'_, Message> {
    let tile_height = metrics(files.zooms).tile_height;
    let range = files
        .layout
        .range(files.viewport.top(), files.listing.len());
    let rows = range.step_by(files.layout.columns).map(|start| {
        let cells =
            (start..start + files.layout.columns).map(|index| match files.listing.get(index) {
                Some(entry) => tile(files, entry, index),
                None => Space::new().width(Length::FillPortion(1)).into(),
            });
        Row::with_children(cells)
            .spacing(SPACING)
            .width(Length::Fill)
            .into()
    });
    let body: Element<'_, Message> = match files.listing.is_empty() {
        true => text(match (files.in_trash(), files.listing.total_len()) {
            (true, 0) => i18n::text("empty-trash-state"),
            (true, _) => i18n::text("no-visible-items"),
            (false, _) => i18n::text("empty-folder"),
        })
        .color(files.skin.dark_foreground)
        .size(TEXT_SIZE)
        .into(),
        false => Column::with_children(rows)
            .spacing(SPACING)
            .width(Length::Fill)
            .into(),
    };
    mouse_area(
        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(PADDING),
    )
    .on_scroll(move |delta| crate::view::wheel::message(delta, tile_height + SPACING))
    .on_move(Message::AreaMoved)
    .on_press(Message::BandPress)
    .on_right_press(Message::ContextBackground)
    .into()
}

fn tile<'a>(files: &'a Files, entry: &'a Entry, index: usize) -> Element<'a, Message> {
    let skin = files.skin;
    let size = metrics(files.zooms);
    let highlight = Highlight::when(
        files.listing.cursor() == Some(index) || files.is_drop_target(DropTarget::Entry(index)),
    );
    let path = files.location.join(&entry.name);
    let place = files
        .places
        .iter()
        .find(|place| place.path == path)
        .map(|place| place.icon);
    let marked = files.listing.is_marked(entry);
    let name = match marked {
        true => format!("✓ {}", entry.name),
        false => entry.name.clone(),
    };
    let color = match (marked, entry.hidden()) {
        (true, _) => skin.cyan,
        (false, true) => skin.dark_foreground,
        _ => skin.foreground,
    };
    let label = text(name)
        .size(13.0)
        .color(color)
        .width(Length::Fill)
        .height(42.0)
        .align_x(Horizontal::Center)
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph);
    let body = column![entry_icon(files, entry, place, size.grid_icon), label]
        .align_x(Horizontal::Center)
        .spacing(6.0)
        .width(Length::Fill);
    let cell = container(body)
        .padding([8.0, 4.0])
        .width(Length::FillPortion(1))
        .height(size.tile_height)
        .align_y(Vertical::Center)
        .clip(true)
        .style(move |_| style::row(skin, highlight));
    let area = mouse_area(cell)
        .on_enter(Message::Hover(DropTarget::Entry(index)))
        .on_exit(Message::Unhover(DropTarget::Entry(index)))
        .on_press(Message::Clicked(index))
        .on_right_press(Message::ContextEntry(index));
    match files.click {
        Click::Double => area.on_double_click(Message::Activated(index)).into(),
        Click::Single => area.into(),
    }
}
