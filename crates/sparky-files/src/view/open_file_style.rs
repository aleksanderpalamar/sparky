use iced::widget::{checkbox, overlay::menu, pick_list, radio};
use iced::{Background, Border, Color, Shadow, Theme};
use sparky_theme::Skin;

pub fn dropdown(skin: Skin) -> impl Fn(&Theme, pick_list::Status) -> pick_list::Style {
    move |_, status| pick_list::Style {
        text_color: skin.foreground,
        placeholder_color: skin.dark_foreground,
        handle_color: skin.foreground,
        background: Background::Color(skin.background),
        border: edge(match status {
            pick_list::Status::Active => skin.dark_foreground,
            _ => skin.accent,
        }),
    }
}

pub fn options(skin: Skin) -> impl Fn(&Theme) -> menu::Style {
    move |_| menu::Style {
        background: Background::Color(Color {
            a: 1.0,
            ..skin.background
        }),
        border: edge(skin.accent),
        text_color: skin.foreground,
        selected_text_color: skin.foreground,
        selected_background: Background::Color(skin.selection),
        shadow: Shadow::default(),
    }
}

pub fn choice(skin: Skin) -> impl Fn(&Theme, radio::Status) -> radio::Style {
    move |_, status| {
        let (radio::Status::Active { is_selected } | radio::Status::Hovered { is_selected }) =
            status;
        radio::Style {
            background: Background::Color(skin.background),
            dot_color: skin.accent,
            border_width: 1.0,
            border_color: match is_selected {
                true => skin.accent,
                false => skin.dark_foreground,
            },
            text_color: Some(skin.foreground),
        }
    }
}

pub fn mark(skin: Skin) -> impl Fn(&Theme, checkbox::Status) -> checkbox::Style {
    move |_, status| {
        let (checkbox::Status::Active { is_checked }
        | checkbox::Status::Hovered { is_checked }
        | checkbox::Status::Disabled { is_checked }) = status;
        let (fill, line) = match is_checked {
            true => (skin.selection, skin.accent),
            false => (skin.background, skin.dark_foreground),
        };
        checkbox::Style {
            background: Background::Color(fill),
            icon_color: skin.foreground,
            border: edge(line),
            text_color: Some(skin.foreground),
        }
    }
}

fn edge(color: Color) -> Border {
    Border {
        color,
        width: 1.0,
        radius: 0.0.into(),
    }
}
