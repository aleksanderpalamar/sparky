use iced::widget::{Space, mouse_area};
use iced::{Element, Length, Task, window};
use iced_layershell::reexport::{
    Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};

use crate::app::{message::Message, state::Bar, surface};
use crate::ui::style::HEIGHT;

pub const NAMESPACE: &str = "sparky-bar-outside";

pub fn watch(bar: &mut Bar) -> Task<Message> {
    let names = bar.output_names();
    let outputs = match names.is_empty() {
        true => vec![OutputOption::Active],
        false => names.into_iter().map(OutputOption::OutputName).collect(),
    };
    let areas: Vec<_> = outputs
        .into_iter()
        .map(|output| (window::Id::unique(), settings(output)))
        .collect();
    bar.panels.outside = areas.iter().map(|(window, _)| *window).collect();
    Task::batch(
        areas
            .into_iter()
            .map(|(window, settings)| surface::create(settings, window)),
    )
}

pub fn ignore(bar: &mut Bar) -> Task<Message> {
    let windows = std::mem::take(&mut bar.panels.outside);
    Task::batch(
        windows
            .into_iter()
            .map(|window| Task::done(Message::RemoveWindow(window))),
    )
}

pub fn view<'a>() -> Element<'a, Message> {
    mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::ClosePanel)
        .on_right_press(Message::ClosePanel)
        .on_middle_press(Message::ClosePanel)
        .into()
}

fn settings(output: OutputOption) -> NewLayerShellSettings {
    NewLayerShellSettings {
        size: None,
        layer: Layer::Top,
        anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
        exclusive_zone: Some(-1),
        margin: Some((HEIGHT as i32, 0, 0, 0)),
        keyboard_interactivity: KeyboardInteractivity::None,
        output_option: output,
        events_transparent: false,
        namespace: Some(NAMESPACE.to_owned()),
    }
}
