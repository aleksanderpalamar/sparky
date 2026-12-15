use std::fmt;

use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    Space, button, checkbox, column, container, mouse_area, pick_list, radio, row, stack, text,
};
use iced::{Color, Element, Length};
use sparky_theme::Skin;
use sparky_ui::style::{Highlight, entry};

use crate::app::message::{Message, OpenFileEvent};
use crate::app::state::{Files, OpenFile};
use crate::domain::application::{Application, Remember};
use crate::domain::entry::{Entry, Kind, Meta};
use crate::domain::icons::IconKind;
use crate::domain::open_habit::Habit;
use crate::domain::size::human;
use crate::i18n;
use crate::view::icon::icon;
use crate::view::open_file_style::{choice, dropdown, mark, options};
use crate::view::style::dialog;

const TEXT: f32 = 13.0;
const ICON: f32 = 40.0;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Offer {
    id: String,
    label: String,
}

impl fmt::Display for Offer {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.label)
    }
}

pub fn layer<'a>(files: &'a Files, base: Element<'a, Message>) -> Element<'a, Message> {
    let Some(window) = files.open_file.as_ref() else {
        return base;
    };
    let backdrop = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::ContextDismiss);
    let centered = container(pane(files, window))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);
    stack![base, backdrop, centered]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn pane(files: &Files, window: &OpenFile) -> Element<'static, Message> {
    let skin = files.skin;
    let title = text(i18n::text("open-file"))
        .size(15)
        .width(Length::Fill)
        .align_x(Horizontal::Center);
    let always = checkbox(window.remember == Remember::Always)
        .label(i18n::text("open-file-always"))
        .text_size(TEXT)
        .size(16)
        .style(mark(skin))
        .on_toggle(|always| Message::OpenFile(OpenFileEvent::Remember(always)));
    let content = column![
        title,
        text(i18n::text("open-file-chosen")).size(TEXT),
        summary(files, window),
        text(i18n::text("open-file-question")).size(TEXT),
        actions(skin, window),
        always,
        buttons(skin, window.ready()),
    ]
    .spacing(14);
    container(content)
        .width(460)
        .padding(20)
        .style(move |_| dialog(skin, skin.lighter_background))
        .into()
}

fn summary(files: &Files, window: &OpenFile) -> Element<'static, Message> {
    let name = window
        .path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file = Entry {
        name: name.clone(),
        kind: Kind::File,
        meta: Meta::Pending,
    };
    let kind = match window.size {
        Some(size) => format!("{} ({})", window.choices.kind, human(size)),
        None => window.choices.kind.clone(),
    };
    let folder = window
        .path
        .parent()
        .map(|folder| files.shown(folder))
        .unwrap_or_default();
    let background = files.skin.background;
    let detail = |line: String| text(line).size(12).color(files.skin.dark_foreground);
    row![
        container(icon(files, IconKind::for_entry(&file, None), ICON))
            .padding(6)
            .style(move |_| container::Style::default().background(background)),
        column![
            text(name).size(14),
            detail(i18n::with("open-file-kind", "kind", kind)),
            detail(i18n::with("open-file-folder", "folder", folder)),
        ]
        .spacing(4)
        .width(Length::Fill),
    ]
    .spacing(12)
    .align_y(Vertical::Center)
    .into()
}

fn actions(skin: Skin, window: &OpenFile) -> Element<'static, Message> {
    let option = |key: &str, action: Habit| {
        radio(i18n::text(key), action, Some(window.action), |action| {
            Message::OpenFile(OpenFileEvent::Action(action))
        })
        .size(16)
        .text_size(TEXT)
        .style(choice(skin))
    };
    let offers = offers(window);
    let current = offers
        .iter()
        .find(|offer| Some(&offer.id) == window.selected.as_ref())
        .cloned();
    let apps = pick_list(offers, current, |offer| {
        Message::OpenFile(OpenFileEvent::Application(offer.id))
    })
    .placeholder(i18n::text("open-file-pick"))
    .text_size(TEXT)
    .width(Length::Fill)
    .menu_height(240)
    .style(dropdown(skin))
    .menu_style(options(skin));
    column![
        row![option("open-file-open", Habit::Open), apps]
            .spacing(12)
            .align_y(Vertical::Center),
        option("open-file-save", Habit::Save),
    ]
    .spacing(10)
    .into()
}

fn offers(window: &OpenFile) -> Vec<Offer> {
    let preferred = window.choices.preferred.as_ref();
    let offer = |app: &Application| Offer {
        id: app.id.clone(),
        label: match Some(&app.id) == preferred {
            true => i18n::with("open-file-default", "name", app.name.clone()),
            false => app.name.clone(),
        },
    };
    let choices = &window.choices;
    choices
        .recommended
        .iter()
        .chain(&choices.others)
        .map(offer)
        .collect()
}

fn buttons(skin: Skin, ready: bool) -> Element<'static, Message> {
    let action = |key: &str, highlight: Highlight, color: Color| {
        button(
            text(i18n::text(key))
                .size(TEXT)
                .color(color)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .width(100)
        .padding([7, 12])
        .style(move |_, status| entry(skin, highlight, status))
    };
    let accepted = match ready {
        true => skin.foreground,
        false => skin.dark_foreground,
    };
    row![
        Space::new().width(Length::Fill),
        action("cancel", Highlight::Plain, skin.foreground).on_press(Message::ContextDismiss),
        action("ok", Highlight::when(ready), accepted)
            .on_press_maybe(ready.then_some(Message::OpenFile(OpenFileEvent::Confirm))),
    ]
    .spacing(10)
    .into()
}
