use iced::widget::{column, container, row, text};
use iced::{Alignment, Element, Length};
use sparky_theme::Skin;

use super::action_with;
use crate::app::message::Message;
use crate::domain::power::{CHOICES, Choice};
use crate::i18n;
use crate::ui::style::ICON_SIZE;
use crate::ui::symbol::picture;

pub fn view<'a>(skin: &Skin) -> Element<'a, Message> {
    column(CHOICES.iter().map(|choice| option(skin, choice)))
        .spacing(6)
        .into()
}

fn option<'a>(skin: &Skin, choice: &Choice) -> Element<'a, Message> {
    let icon = container(picture(choice.icon, skin.foreground, choice.glyph))
        .center_x(ICON_SIZE)
        .center_y(ICON_SIZE);
    let content = row![icon, text(i18n::text(choice.label)).size(13)]
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill);
    action_with(skin, content, Message::Power(choice.action))
}
