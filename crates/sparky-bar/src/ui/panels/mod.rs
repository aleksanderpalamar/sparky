mod agents;
#[cfg(test)]
mod agents_tests;
mod audio;
mod bluetooth;
mod bluetooth_rows;
mod calendar;
mod center;
mod forms;
mod network;
mod network_metrics;
mod parts;
mod pomodoro;
mod pomodoro_settings;
mod power;
mod style;

use iced::widget::{button, column, container, rule, scrollable, text};
use iced::{Element, Length};
use sparky_theme::Skin;

use crate::app::{message::Message, panel_state::Panels};
use crate::domain::panel::PanelKind;
use crate::i18n;

pub fn view<'a>(
    skin: &Skin,
    panels: &'a Panels,
    center: &'a crate::app::center_state::CenterState,
    pomodoro: &'a crate::app::pomodoro::PomodoroState,
    kind: PanelKind,
) -> Element<'a, Message> {
    let normal = match kind {
        PanelKind::Clock => center::view(skin, center),
        PanelKind::Audio => audio::view(skin, panels),
        PanelKind::Network => network::view(skin, panels),
        PanelKind::Bluetooth => bluetooth::view(skin, panels),
        PanelKind::Agents => agents::view(skin, panels),
        PanelKind::Pomodoro => pomodoro::view(skin, pomodoro),
        PanelKind::Power => power::view(skin),
    };
    let body = forms::prompt(skin, panels).unwrap_or(normal);
    let body = match kind {
        PanelKind::Clock => body,
        _ => scrollable(body).height(Length::Fill).into(),
    };
    let mut content = if kind == PanelKind::Clock {
        column![
            text(i18n::text("calendar-and-notifications"))
                .size(16)
                .color(skin.foreground),
            rule::horizontal(1),
            body
        ]
        .spacing(12)
    } else {
        column![body].spacing(10)
    };
    if panels.pending.contains_key(&kind) {
        content = content.push(
            text(i18n::text("operation-pending"))
                .size(12)
                .color(skin.accent),
        );
    }
    if let Some(error) = panels.errors.get(&kind) {
        content = content.push(text(error).size(12).color(skin.urgent));
    }
    let skin = *skin;
    if kind == PanelKind::Clock {
        content = content.push(
            text(i18n::text("clock-hint"))
                .size(11)
                .color(skin.dark_foreground),
        );
    }
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| style::surface(skin))
        .into()
}

pub fn action<'a>(skin: &Skin, label: impl Into<String>, message: Message) -> Element<'a, Message> {
    action_with(skin, text(label.into()).size(12), message)
}

fn action_with<'a>(
    skin: &Skin,
    content: impl Into<Element<'a, Message>>,
    message: Message,
) -> Element<'a, Message> {
    let skin = *skin;
    button(content)
        .padding([6, 8])
        .on_press(message)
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

#[cfg(test)]
pub(crate) mod fixtures;
#[cfg(test)]
mod render_tests;
