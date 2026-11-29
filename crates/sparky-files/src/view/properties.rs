use iced::widget::{Column, Row, Space, button, column, container, mouse_area, row, stack, text};
use sparky_ui::style::{self, Highlight};
use std::path::PathBuf;
use std::time::SystemTime;

use fluent_bundle::FluentArgs;
use iced::{Background, Border, Element, Length};
use sparky_theme::Skin;

use crate::app::message::Message;
use crate::app::state::Files;
use crate::domain::entry::Kind;
use crate::domain::permissions::{ACCESSES, Access, Bit, CLASSES, Class, State, state};
use crate::domain::properties::{Checksum, Contents, Properties};
use crate::domain::size::human;
use crate::i18n;

pub fn layer<'a>(files: &'a Files, base: Element<'a, Message>) -> Element<'a, Message> {
    let Some(details) = files.details.as_ref() else {
        return base;
    };
    let backdrop = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::ContextDismiss);
    let centered = container(pane(files.skin, details))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);
    stack![base, backdrop, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn pane(skin: Skin, details: &Properties) -> Element<'static, Message> {
    let heading = row![
        text(i18n::text("menu-properties"))
            .size(16)
            .width(Length::Fill),
        button("×").on_press(Message::ContextDismiss),
    ];
    let content = rows(details)
        .into_iter()
        .fold(column![heading].spacing(10), |content, (label, value)| {
            content.push(field(skin, i18n::text(label), value))
        });
    let content = [
        checksum(skin, &details.checksum),
        permissions(skin, &details.modes),
    ]
    .into_iter()
    .flatten()
    .fold(content, Column::push);
    container(content)
        .width(480)
        .padding(16)
        .style(move |_| container::Style {
            background: Some(Background::Color(skin.raised)),
            text_color: Some(skin.foreground),
            border: Border {
                color: skin.accent,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn field(skin: Skin, label: String, value: String) -> Element<'static, Message> {
    row![
        text(label).size(12).color(skin.dark_foreground).width(110),
        text(value)
            .size(13)
            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(8)
    .into()
}

fn rows(details: &Properties) -> Vec<(&'static str, String)> {
    let path = details.path.display().to_string();
    if details.selected > 1 {
        return vec![
            ("name", i18n::counted("selected-items", details.selected)),
            ("path", path),
            ("size", contents(details.contents)),
        ];
    }
    let name = details
        .path
        .file_name()
        .map_or_else(|| path.clone(), |name| name.to_string_lossy().into_owned());
    let (kind, size) = match details.kind {
        Kind::Directory => ("folder", ("contents", contents(details.contents))),
        Kind::File => ("file", ("size", human(details.size))),
    };
    let mut rows = vec![
        ("name", name),
        ("type", i18n::text(kind)),
        ("path", path),
        size,
    ];
    let moment = |time: Option<SystemTime>| time.map(crate::view::labels::moment);
    rows.push((
        "modified",
        moment(details.modified).unwrap_or_else(|| i18n::text("unknown")),
    ));
    rows.extend(moment(details.created).map(|text| ("created", text)));
    rows.extend(moment(details.accessed).map(|text| ("accessed", text)));
    rows.push(("permissions", format!("{:04o}", details.permissions)));
    rows
}

fn contents(contents: Contents) -> String {
    match contents {
        Contents::None => "—".to_owned(),
        Contents::Counting => i18n::text("counting"),
        Contents::Denied => i18n::text("no-access"),
        Contents::Counted {
            items,
            bytes,
            partial,
        } => {
            let mut args = FluentArgs::new();
            args.set("count", items);
            args.set("size", human(bytes));
            let key = match partial {
                true => "contents-partial",
                false => "contents-summary",
            };
            i18n::message(key, Some(&args))
        }
    }
}

fn checksum(skin: Skin, checksum: &Checksum) -> Option<Element<'static, Message>> {
    let label = i18n::text("checksum");
    match checksum {
        Checksum::None => None,
        Checksum::Available => Some(
            row![
                text(label).size(12).color(skin.dark_foreground).width(110),
                button(text(i18n::text("checksum-calculate")).size(12))
                    .on_press(Message::CalculateChecksum),
            ]
            .spacing(8)
            .into(),
        ),
        Checksum::Calculating => Some(field(skin, label, i18n::text("counting"))),
        Checksum::Done(sum) | Checksum::Failed(sum) => Some(field(skin, label, sum.clone())),
    }
}

fn permissions(skin: Skin, modes: &[(PathBuf, u32)]) -> Option<Element<'static, Message>> {
    if modes.is_empty() {
        return None;
    }
    let values: Vec<u32> = modes.iter().map(|(_, mode)| *mode).collect();
    let lines = CLASSES.map(|class| {
        let toggles = ACCESSES.map(|access| toggle(skin, &values, Bit { class, access }));
        row![
            text(i18n::text(class_label(class)))
                .size(12)
                .color(skin.dark_foreground)
                .width(110),
            Row::with_children(toggles).spacing(4),
        ]
        .spacing(8)
        .into()
    });
    Some(Column::with_children(lines).spacing(6).into())
}

fn toggle(skin: Skin, values: &[u32], bit: Bit) -> Element<'static, Message> {
    let current = state(values, bit);
    let mark = match current {
        State::On => "✓ ",
        State::Mixed => "– ",
        State::Off => "",
    };
    let label = match bit.access {
        Access::Read => "perm-read",
        Access::Write => "perm-write",
        Access::Execute => "perm-execute",
    };
    button(text(format!("{mark}{}", i18n::text(label))).size(12))
        .padding([4, 8])
        .on_press(Message::TogglePermission(bit))
        .style(move |_, status| style::entry(skin, Highlight::when(current == State::On), status))
        .into()
}

fn class_label(class: Class) -> &'static str {
    match class {
        Class::Owner => "perm-owner",
        Class::Group => "perm-group",
        Class::Others => "perm-others",
    }
}
