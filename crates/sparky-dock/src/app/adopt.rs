use iced::Task;
use sparky_xdg::origin::Mounted;

use super::message::Message;
use super::state::Dock;
use crate::adapters::catalog;
use crate::domain::strays::strays;

pub fn adopt(dock: &mut Dock) -> Task<Message> {
    let found = fresh_strays(dock);
    if found.is_empty() {
        return Task::none();
    }
    Task::perform(
        async { tokio::task::spawn_blocking(move || catalog::adopted_apps(&found)).await },
        |apps| Message::Catalog(apps.unwrap_or_default()),
    )
}

pub fn fresh_strays(dock: &mut Dock) -> Vec<Mounted> {
    if !dock.catalogued {
        return Vec::new();
    }
    let found = strays(&dock.apps, &dock.windows, &dock.tried);
    dock.tried
        .extend(found.iter().map(|mounted| mounted.image.clone()));
    found
}
