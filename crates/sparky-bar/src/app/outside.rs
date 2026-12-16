use iced::widget::{Space, mouse_area};
use iced::{Element, Length, Task, window};
use iced_layershell::reexport::{
    Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};

use crate::app::{message::Message, state::Bar, surface};
use crate::domain::monitor::Strip;
use crate::ui::style::HEIGHT;

pub const NAMESPACE: &str = "sparky-bar-outside";

pub fn watch(bar: &mut Bar) -> Task<Message> {
    let monitors = bar.monitors();
    let found = match monitors.is_empty() {
        true => vec![settings(OutputOption::Active, Strip::Shown)],
        false => monitors
            .into_iter()
            .map(|monitor| settings(OutputOption::OutputName(monitor.name), monitor.strip))
            .collect(),
    };
    let areas: Vec<_> = found
        .into_iter()
        .map(|settings| (window::Id::unique(), settings))
        .collect();
    bar.panels.outside = areas.iter().map(|(window, _)| *window).collect();
    areas
        .into_iter()
        .fold(Task::none(), |created, (window, settings)| {
            created.chain(surface::create(settings, window))
        })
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

fn settings(output: OutputOption, strip: Strip) -> NewLayerShellSettings {
    let top = match strip {
        Strip::Shown => HEIGHT as i32,
        Strip::Hidden => 0,
    };
    NewLayerShellSettings {
        size: None,
        layer: Layer::Overlay,
        anchor: Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right,
        exclusive_zone: Some(-1),
        margin: Some((top, 0, 0, 0)),
        keyboard_interactivity: KeyboardInteractivity::None,
        output_option: output,
        events_transparent: false,
        namespace: Some(NAMESPACE.to_owned()),
    }
}
