use iced::widget::{Space, container, stack};
use iced::{Background, Border, Color, Element, Length, Padding};
use sparky_theme::Skin;

use crate::app::message::Message;
use crate::app::state::Files;

const FILL: f32 = 0.2;
const OUTLINE: f32 = 1.0;

pub fn with_band<'a>(files: &Files, body: Element<'a, Message>) -> Element<'a, Message> {
    let Some(rectangle) = files.banding.rectangle() else {
        return body;
    };
    let skin = files.skin;
    let band = container(Space::new().width(rectangle.width).height(rectangle.height))
        .style(move |_| style(skin));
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

fn style(skin: Skin) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color {
            a: FILL,
            ..skin.accent
        })),
        border: Border {
            color: skin.accent,
            width: OUTLINE,
            ..Border::default()
        },
        ..container::Style::default()
    }
}
