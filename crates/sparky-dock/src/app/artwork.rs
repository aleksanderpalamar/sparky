use std::collections::HashMap;

use iced::Task;
use sparky_launcher::app::pictures::Shown;

use super::message::Message;
use super::state::Dock;
use crate::adapters::icons;
use crate::domain::app::App;
use crate::ports::Painter;

pub fn repainted(painter: &dyn Painter, apps: &[App]) -> HashMap<String, Shown> {
    if let Err(error) = painter.paint() {
        eprintln!("sparky-dock: icones nao refeitos: {error}");
    }
    icons::resolve(apps)
}

pub fn repaint_icons(dock: &Dock) -> Task<Message> {
    let apps = dock.apps.clone();
    let painter = dock.painter.clone();
    Task::perform(
        async move { tokio::task::spawn_blocking(move || repainted(painter.as_ref(), &apps)).await },
        |icons| Message::Icons(icons.unwrap_or_default()),
    )
}

pub fn load_icons(dock: &Dock) -> Task<Message> {
    let apps = dock.apps.clone();
    Task::perform(
        async move { tokio::task::spawn_blocking(move || icons::resolve(&apps)).await },
        |icons| Message::Icons(icons.unwrap_or_default()),
    )
}
