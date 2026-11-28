use iced::alignment::Vertical;
use iced::widget::{button, column, container, image, row, stack, text};
use iced::{ContentFit, Element, Length};
use sparky_theme::Skin;
use sparky_ui::style::{self, Highlight, PADDING, SMALL_TEXT, SPACING, TEXT_SIZE};

use crate::app::message::{GalleryEvent, Message};
use crate::app::state::Files;
use crate::i18n;

pub fn layer<'a>(files: &'a Files, base: Element<'a, Message>) -> Element<'a, Message> {
    let Some(gallery) = files.gallery.as_ref() else {
        return base;
    };
    let skin = files.skin;
    let name = gallery
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bar = row![
        text(name)
            .size(TEXT_SIZE)
            .color(skin.bright_foreground)
            .width(Length::Fill),
        control(skin, i18n::text("gallery-previous"), GalleryEvent::Previous),
        control(skin, i18n::text("gallery-next"), GalleryEvent::Next),
        control(skin, "×".to_owned(), GalleryEvent::Close),
    ]
    .spacing(SPACING)
    .align_y(Vertical::Center);
    let body: Element<'a, Message> = match (&gallery.image, gallery.failed) {
        (Some(handle), _) => image(handle.clone())
            .content_fit(ContentFit::Contain)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        (None, true) => status(skin, i18n::text("gallery-failed")),
        (None, false) => status(skin, i18n::text("gallery-loading")),
    };
    let pane = container(column![bar, body].spacing(SPACING).padding(PADDING))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| crate::view::style::dialog(skin, skin.background));
    stack![base, pane]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn control(skin: Skin, label: String, event: GalleryEvent) -> Element<'static, Message> {
    button(text(label).size(SMALL_TEXT))
        .padding([6, 8])
        .on_press(Message::Gallery(event))
        .style(move |_, status| style::entry(skin, Highlight::Plain, status))
        .into()
}

fn status(skin: Skin, label: String) -> Element<'static, Message> {
    container(text(label).size(TEXT_SIZE).color(skin.dark_foreground))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
}
