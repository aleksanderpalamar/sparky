use iced::widget::{Space, column, container, mouse_area};
use iced::{Background, Element, Length, Theme, border};

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::scrollbar::{Grip, Leap};
use crate::view::style::SCROLLBAR_WIDTH;

pub fn with_bar<'a>(files: &Files, body: Element<'a, Message>) -> Element<'a, Message> {
    let both = iced::widget::row![body, bar(files)]
        .width(Length::Fill)
        .height(Length::Fill);
    mouse_area(both)
        .on_scroll(crate::view::wheel::message)
        .into()
}

fn bar<'a>(files: &Files) -> Element<'a, Message> {
    let track = files.bar_track();
    let Some(thumb) = files.bar_span().thumb(track) else {
        return Space::new().width(SCROLLBAR_WIDTH).into();
    };
    let held = files.grip != Grip::Idle;
    let after = (track - thumb.offset - thumb.length).max(0.0);
    let handle = container(Space::new().width(Length::Fill).height(thumb.length))
        .style(move |theme: &Theme| paint(handle_color(theme, held)));
    let rail = column![
        mouse_area(gap(thumb.offset)).on_press(Message::BarLeap(Leap::Up)),
        mouse_area(handle).on_press(Message::BarGrab),
        mouse_area(gap(after)).on_press(Message::BarLeap(Leap::Down)),
    ];
    container(rail)
        .width(SCROLLBAR_WIDTH)
        .height(track)
        .style(|theme: &Theme| paint(theme.extended_palette().background.weak.color.into()))
        .into()
}

fn gap<'a>(height: f32) -> Element<'a, Message> {
    Space::new().width(Length::Fill).height(height).into()
}

fn handle_color(theme: &Theme, held: bool) -> Background {
    let palette = theme.extended_palette();
    match held {
        true => palette.primary.strong.color.into(),
        false => palette.background.strongest.color.into(),
    }
}

fn paint(background: Background) -> container::Style {
    container::Style {
        background: Some(background),
        border: border::rounded(2),
        ..container::Style::default()
    }
}
