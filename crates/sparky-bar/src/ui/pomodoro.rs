use std::time::Duration;

use iced::widget::{Space, container, mouse_area, row, stack, text};
use iced::{Alignment, Color, Element, Length, mouse};
use sparky_pomodoro::cycle::Phase;
use sparky_pomodoro::format;
use sparky_pomodoro::timer::Activity;
use sparky_theme::Skin;

use crate::ui::style::{FONT, PADDING_X, TEXT_SIZE};
use crate::ui::symbol::picture;

pub const ICON: &str = "sparky-pomodoro-symbolic";
pub const GLYPH: &str = "󱎫";
const UNDERLINE: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    Plain,
    Focus,
    Break,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Face {
    pub tint: Tint,
    pub label: Option<String>,
    pub underline: bool,
}

pub fn face(activity: Activity, phase: Phase, left: Duration) -> Face {
    match activity {
        Activity::Ready => Face {
            tint: Tint::Plain,
            label: None,
            underline: false,
        },
        Activity::Paused => Face {
            tint: Tint::Paused,
            label: Some(format::short(left)),
            underline: false,
        },
        Activity::Running => Face {
            tint: match phase.is_break() {
                true => Tint::Break,
                false => Tint::Focus,
            },
            label: Some(format::short(left)),
            underline: true,
        },
    }
}

pub fn color(skin: &Skin, tint: Tint) -> Color {
    match tint {
        Tint::Plain => skin.foreground,
        Tint::Focus => skin.accent,
        Tint::Break => skin.cyan,
        Tint::Paused => skin.dark_foreground,
    }
}

pub fn applet<'a, M: Clone + 'a>(skin: &Skin, face: Face, on_open: M) -> Element<'a, M> {
    let tint = color(skin, face.tint);
    let mut content = row![picture(ICON, tint, GLYPH)]
        .spacing(6)
        .align_y(Alignment::Center);
    if let Some(label) = face.label {
        content = content.push(
            text(label)
                .font(FONT)
                .size(TEXT_SIZE)
                .color(skin.foreground),
        );
    }
    let body = container(content)
        .height(Length::Fill)
        .padding([0.0, PADDING_X / 2.0])
        .align_y(Alignment::Center);
    let marker = container(Space::new().width(Length::Fill).height(UNDERLINE)).style(move |_| {
        container::Style {
            background: face.underline.then(|| tint.into()),
            ..container::Style::default()
        }
    });
    let underline = container(marker)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::End);
    mouse_area(stack![body, underline])
        .on_press(on_open)
        .interaction(mouse::Interaction::Pointer)
        .into()
}

pub fn status(activity: Activity, phase: Phase) -> &'static str {
    match (activity, phase.is_break()) {
        (Activity::Ready, _) => "pomodoro-status-ready",
        (Activity::Paused, _) => "pomodoro-status-paused",
        (Activity::Running, false) => "pomodoro-status-focus",
        (Activity::Running, true) => "pomodoro-status-break",
    }
}
