use iced::widget::{Space, container, mouse_area, stack, svg, text};
use iced::{Alignment, Border, Color, Element, Length, mouse};
use sparky_theme::Skin;

use crate::adapters::icons::Icons;
use crate::domain::bell::Bell;
use crate::domain::tray::TrayIcon;
use crate::ui::style::{FONT, ICON_SIZE, PADDING_X};

const RINGING: &str = "preferences-system-notifications-symbolic";
const SILENCED: &str = "notifications-disabled-symbolic";
const DOT: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    pub name: &'static str,
    pub dotted: bool,
}

pub fn face(bell: Bell) -> Face {
    match bell {
        Bell::Normal => Face {
            name: RINGING,
            dotted: false,
        },
        Bell::Unread => Face {
            name: RINGING,
            dotted: true,
        },
        Bell::Silenced => Face {
            name: SILENCED,
            dotted: false,
        },
    }
}

pub fn bell<'a, M: Clone + 'a>(skin: &Skin, state: Bell, on_open: M) -> Element<'a, M> {
    let face = face(state);
    let picture = picture(face.name, skin.foreground);
    let shown: Element<'a, M> = match face.dotted {
        true => stack![picture, dot(skin)].into(),
        false => picture,
    };
    let body = container(shown)
        .height(Length::Fill)
        .padding([0.0, PADDING_X / 2.0])
        .align_y(Alignment::Center);
    mouse_area(body)
        .on_press(on_open)
        .interaction(mouse::Interaction::Pointer)
        .into()
}

fn picture<'a, M: 'a>(name: &str, color: Color) -> Element<'a, M> {
    match Icons::shared().resolve(name, None) {
        Some(TrayIcon::Symbolic(path)) => svg(sparky_ui::vector::handle(path))
            .width(ICON_SIZE)
            .height(ICON_SIZE)
            .style(move |_, _| svg::Style { color: Some(color) })
            .into(),
        _ => text(glyph(name))
            .font(FONT)
            .size(ICON_SIZE)
            .color(color)
            .into(),
    }
}

fn glyph(name: &str) -> &'static str {
    match name {
        SILENCED => "󰂛",
        _ => "󰂚",
    }
}

fn dot<'a, M: 'a>(skin: &Skin) -> Element<'a, M> {
    let accent = skin.accent;
    let background = skin.background;
    let mark = container(Space::new().width(DOT).height(DOT)).style(move |_| container::Style {
        background: Some(accent.into()),
        border: Border {
            color: background,
            width: 1.0,
            radius: (DOT / 2.0).into(),
        },
        ..container::Style::default()
    });
    container(mark)
        .width(ICON_SIZE)
        .height(ICON_SIZE)
        .align_x(Alignment::End)
        .align_y(Alignment::Start)
        .into()
}
