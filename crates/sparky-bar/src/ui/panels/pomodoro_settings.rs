use iced::widget::{button, column, container, row, rule, text};
use iced::{Alignment, Element, Length};
use sparky_pomodoro::settings::{Field, Settings, Step, Switch};
use sparky_theme::Skin;

use super::parts;
use crate::app::message::Message;
use crate::app::pomodoro::Action;
use crate::i18n;

const STEPPER: f32 = 30.0;
const VALUE: f32 = 70.0;

pub fn view<'a>(skin: &Skin, settings: Settings) -> Element<'a, Message> {
    let fields = [
        (Field::Focus, "pomodoro-focus-time"),
        (Field::ShortBreak, "pomodoro-short-break"),
        (Field::LongBreak, "pomodoro-long-break"),
        (Field::Cycles, "pomodoro-cycles"),
    ];
    let mut content = column![parts::section(skin, i18n::text("pomodoro-settings"))].spacing(10);
    for (field, label) in fields {
        content = content.push(stepper(skin, settings, field, label));
    }
    content = content.push(rule::horizontal(1));
    for (switch, label) in [
        (Switch::AutoBreaks, "pomodoro-auto-breaks"),
        (Switch::Sound, "pomodoro-sound"),
    ] {
        content = content.push(option(skin, settings.enabled(switch), switch, label));
    }
    content.into()
}

fn stepper<'a>(skin: &Skin, settings: Settings, field: Field, label: &str) -> Element<'a, Message> {
    let value = settings.value(field);
    let shown = match field {
        Field::Cycles => value.to_string(),
        _ => i18n::with("pomodoro-minutes", "minutes", &value.to_string()),
    };
    row![
        text(i18n::text(label))
            .size(12)
            .color(skin.foreground)
            .width(Length::Fill),
        step(skin, "−", Action::Adjust(field, Step::Less)),
        container(text(shown).size(12).color(skin.foreground))
            .width(VALUE)
            .center_x(VALUE),
        step(skin, "+", Action::Adjust(field, Step::More)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

fn step<'a>(skin: &Skin, sign: &'static str, action: Action) -> Element<'a, Message> {
    let skin = *skin;
    button(container(text(sign).size(14)).center(Length::Fill))
        .width(STEPPER)
        .height(STEPPER)
        .padding(0)
        .on_press(Message::Pomodoro(action))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(skin.fill(if hovered { 0.16 } else { 0.08 }).into()),
                text_color: skin.foreground,
                ..Default::default()
            }
        })
        .into()
}

fn option<'a>(skin: &Skin, on: bool, switch: Switch, label: &str) -> Element<'a, Message> {
    row![
        text(i18n::text(label))
            .size(12)
            .color(skin.foreground)
            .width(Length::Fill),
        parts::switch(*skin, on, Message::Pomodoro(Action::Switch(switch))),
    ]
    .align_y(Alignment::Center)
    .into()
}
