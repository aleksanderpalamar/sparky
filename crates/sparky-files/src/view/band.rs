use iced::widget::{Space, container, stack};
use iced::{Element, Length, Padding};

use crate::app::message::Message;
use crate::app::state::Files;
use crate::view::selection_style;

pub fn with_band<'a>(files: &Files, body: Element<'a, Message>) -> Element<'a, Message> {
    let Some(rectangle) = files.banding.rectangle() else {
        return body;
    };
    let skin = files.skin;
    let band = container(Space::new().width(rectangle.width).height(rectangle.height))
        .style(move |_| selection_style::band(skin));
    let placed = container(band)
        .padding(Padding {
            top: rectangle.y,
            left: rectangle.x,
            ..Padding::ZERO
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true);
    stack![body, placed]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
