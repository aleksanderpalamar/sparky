use iced::widget::{Space, button, column, container, progress_bar, row, rule, text};
use iced::{Alignment, Border, Element, Length};
use sparky_pomodoro::cycle::{Cycle, Phase};
use sparky_pomodoro::format;
use sparky_pomodoro::timer::Activity;
use sparky_theme::Skin;

use super::{parts, pomodoro_settings};
use crate::app::message::Message;
use crate::app::pomodoro::{Action, PomodoroState};
use crate::i18n;
use crate::ui::pomodoro::{ICON, status};

const DOT: (f32, f32) = (28.0, 10.0);

pub fn view<'a>(skin: &Skin, state: &'a PomodoroState) -> Element<'a, Message> {
    let timer = &state.timer;
    let cycle = timer.cycle();
    let heading = parts::heading(
        skin,
        ICON,
        i18n::text("pomodoro"),
        i18n::text(status(timer.activity(), cycle.phase)),
        None,
    );
    let mut round = fluent_bundle::FluentArgs::new();
    round.set("round", cycle.round);
    round.set("total", timer.settings().cycles);
    let mut content = column![
        heading,
        rule::horizontal(1),
        tabs(skin, cycle.phase),
        column![
            text(format::clock(timer.remaining(state.moment)))
                .size(56)
                .color(skin.bright_foreground),
            text(i18n::message("pomodoro-round", Some(&round)))
                .size(13)
                .color(skin.accent),
        ]
        .spacing(2)
        .align_x(Alignment::Center)
        .width(Length::Fill),
        progress(skin, timer.progress(state.moment)),
        dots(skin, cycle, timer.settings().cycles),
        controls(skin, timer.activity()),
        rule::horizontal(1),
        pomodoro_settings::view(skin, timer.settings()),
    ]
    .spacing(14);
    if let Some(error) = &state.error {
        content = content.push(text(error).size(11).color(skin.urgent));
    }
    content.width(Length::Fill).into()
}

fn tabs<'a>(skin: &Skin, current: Phase) -> Element<'a, Message> {
    let labels = [
        "pomodoro-focus",
        "pomodoro-short-break",
        "pomodoro-long-break",
    ];
    let mut tabs = row![].spacing(8);
    for (phase, label) in Phase::ALL.into_iter().zip(labels) {
        tabs = tabs.push(tab(skin, i18n::text(label), phase == current, phase));
    }
    tabs.into()
}

fn tab<'a>(skin: &Skin, label: String, selected: bool, phase: Phase) -> Element<'a, Message> {
    let skin = *skin;
    button(container(text(label).size(12)).center_x(Length::Fill))
        .width(Length::Fill)
        .padding([7, 6])
        .on_press(Message::Pomodoro(Action::Select(phase)))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    skin.fill(if selected || hovered { 0.16 } else { 0.08 })
                        .into(),
                ),
                text_color: skin.foreground,
                border: Border {
                    color: skin.foreground,
                    width: if selected { 1.0 } else { 0.0 },
                    radius: 0.0.into(),
                },
                ..Default::default()
            }
        })
        .into()
}

fn progress<'a>(skin: &Skin, done: f32) -> Element<'a, Message> {
    let skin = *skin;
    progress_bar(0.0..=1.0, done)
        .girth(6)
        .style(move |_| progress_bar::Style {
            background: skin.fill(0.16).into(),
            bar: skin.accent.into(),
            border: Border::default(),
        })
        .into()
}

fn dots<'a>(skin: &Skin, cycle: Cycle, total: u8) -> Element<'a, Message> {
    let mut dots = row![].spacing(8);
    for round in 1..=total {
        dots = dots.push(dot(*skin, round.cmp(&cycle.round)));
    }
    container(dots).center_x(Length::Fill).into()
}

fn dot<'a>(skin: Skin, place: std::cmp::Ordering) -> Element<'a, Message> {
    let (fill, edge) = match place {
        std::cmp::Ordering::Less => (skin.accent, 0.0),
        std::cmp::Ordering::Equal => (skin.accent, 1.0),
        std::cmp::Ordering::Greater => (skin.fill(0.16), 0.0),
    };
    container(Space::new().width(DOT.0).height(DOT.1))
        .style(move |_| container::Style {
            background: Some(fill.into()),
            border: Border {
                color: skin.foreground,
                width: edge,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn controls<'a>(skin: &Skin, activity: Activity) -> Element<'a, Message> {
    let (glyph, label) = match activity {
        Activity::Ready => ("󰐊", "pomodoro-start"),
        Activity::Running => ("󰏤", "pomodoro-pause"),
        Activity::Paused => ("󰐊", "pomodoro-resume"),
    };
    row![
        control(skin, glyph, label, Action::Toggle, Length::FillPortion(3)),
        control(
            skin,
            "󰑓",
            "pomodoro-reset",
            Action::Reset,
            Length::FillPortion(2)
        ),
        control(
            skin,
            "󰒭",
            "pomodoro-skip",
            Action::Skip,
            Length::FillPortion(2)
        ),
    ]
    .spacing(8)
    .into()
}

fn control<'a>(
    skin: &Skin,
    glyph: &'static str,
    label: &str,
    action: Action,
    width: Length,
) -> Element<'a, Message> {
    let skin = *skin;
    let content = row![text(glyph).size(16), text(i18n::text(label)).size(12)]
        .spacing(8)
        .align_y(Alignment::Center);
    button(content)
        .width(width)
        .padding([8, 10])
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
