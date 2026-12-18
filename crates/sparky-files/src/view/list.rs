use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Column, column, container, mouse_area, row, text};
use iced::{Color, Element, Length};
use sparky_theme::Skin;

use crate::app::message::Message;
use crate::app::sorting::arrow;
use crate::app::state::Files;
use crate::domain::drop::DropTarget;
use crate::domain::entry::Entry;
use crate::domain::order::SortKey;
use crate::domain::preferences::Click;
use crate::i18n;
use crate::view::band::with_band;
use crate::view::icon::entry_icon;
use crate::view::labels::{self, Tone};
use crate::view::scrollbar::with_bar;
use crate::view::selection_style;
use crate::view::style::{DATE_WIDTH, ROW_HEIGHT, SIZE_WIDTH, metrics};
use sparky_ui::style::{Highlight, PADDING, SMALL_TEXT, SPACING, TEXT_SIZE};

pub fn list(files: &Files) -> Element<'_, Message> {
    let row_height = metrics(files.zooms).row_height;
    let range = files.viewport.range(files.listing.len());
    let rows = range.filter_map(|index| {
        let entry = files.listing.get(index)?;
        let highlight = Highlight::when(
            files.listing.is_chosen(index) || files.is_drop_target(DropTarget::Entry(index)),
        );
        Some(entry_row(files, entry, index, highlight))
    });
    let body: Element<'_, Message> = match files.listing.is_empty() {
        true => empty(files.skin, files.in_trash(), files.listing.total_len()),
        false => Column::with_children(rows).into(),
    };
    let content = container(body).width(Length::Fill).height(Length::Fill);
    let area = mouse_area(with_band(files, content.into()))
        .on_scroll(move |delta| crate::view::wheel::message(delta, row_height))
        .on_move(Message::AreaMoved)
        .on_press(Message::BandPress)
        .on_right_press(Message::ContextBackground);
    column![titles(files), with_bar(files, area.into())]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn entry_row<'a>(
    files: &'a Files,
    entry: &'a Entry,
    row_index: usize,
    highlight: Highlight,
) -> Element<'a, Message> {
    let skin = files.skin;
    let size = metrics(files.zooms);
    let tone = labels::tone(entry);
    let path = files.location.join(&entry.name);
    let place = files
        .places
        .iter()
        .find(|place| place.path == path)
        .map(|place| place.icon);
    let line = row![
        entry_icon(files, entry, place, size.list_icon),
        text(labels::name(entry))
            .size(TEXT_SIZE)
            .color(tone_color(skin, tone))
            .width(Length::Fill),
        text(labels::size(entry))
            .size(SMALL_TEXT)
            .width(SIZE_WIDTH)
            .align_x(Horizontal::Right),
        text(labels::date(entry))
            .size(SMALL_TEXT)
            .width(DATE_WIDTH)
            .align_x(Horizontal::Right),
    ]
    .spacing(SPACING)
    .align_y(Vertical::Center);
    let cell = container(line)
        .height(size.row_height)
        .width(Length::Fill)
        .padding([0.0, PADDING])
        .align_y(Vertical::Center)
        .style(move |_| selection_style::item(skin, highlight));
    let area = mouse_area(cell)
        .on_enter(Message::Hover(DropTarget::Entry(row_index)))
        .on_exit(Message::Unhover(DropTarget::Entry(row_index)))
        .on_press(Message::Clicked(row_index))
        .on_right_press(Message::ContextEntry(row_index));
    match files.click {
        Click::Double => area.on_double_click(Message::Activated(row_index)).into(),
        Click::Single => area.into(),
    }
}

fn titles(files: &Files) -> Element<'static, Message> {
    let date_title = i18n::text(match files.in_trash() {
        true => "deleted-on",
        false => "modified",
    });
    let order = files.listing.order();
    let skin = files.skin;
    let title = |label: &str, key: SortKey, width: Length, align: Horizontal| {
        let mark = match order.key == key {
            true => format!(" {}", arrow(order.direction)),
            false => String::new(),
        };
        let label = text(format!("{label}{mark}"))
            .size(SMALL_TEXT)
            .color(skin.dark_foreground)
            .width(width)
            .align_x(align);
        mouse_area(label).on_press(Message::Sort(key))
    };
    let line = row![
        title("Nome", SortKey::Name, Length::Fill, Horizontal::Left),
        title(
            "Tamanho",
            SortKey::Size,
            SIZE_WIDTH.into(),
            Horizontal::Right
        ),
        title(
            &date_title,
            SortKey::Modified,
            DATE_WIDTH.into(),
            Horizontal::Right
        ),
    ]
    .spacing(SPACING)
    .align_y(Vertical::Center);
    container(line)
        .height(ROW_HEIGHT)
        .padding([0.0, PADDING])
        .align_y(Vertical::Center)
        .into()
}

fn empty(skin: Skin, trash: bool, total: usize) -> Element<'static, Message> {
    let label = match (trash, total) {
        (true, 0) => i18n::text("empty-trash-state"),
        (true, _) => i18n::text("no-visible-items"),
        (false, _) => i18n::text("empty-folder"),
    };
    container(text(label).size(TEXT_SIZE).color(skin.dark_foreground))
        .padding(PADDING)
        .into()
}

fn tone_color(skin: Skin, tone: Tone) -> Color {
    match tone {
        Tone::Directory => skin.accent,
        Tone::File => skin.foreground,
        Tone::Hidden => skin.dark_foreground,
    }
}
