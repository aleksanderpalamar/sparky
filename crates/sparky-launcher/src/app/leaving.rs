use std::time::Duration;

use iced::Task;

use crate::adapters::glass::closing;
use crate::app::message::Message;
use crate::app::state::Launcher;

pub const LEAVE: Duration = Duration::from_millis(220);

pub fn leave(launcher: &mut Launcher) -> Task<Message> {
    if launcher.leaving {
        return Task::none();
    }
    launcher.leaving = true;
    closing(launcher.mode.namespace());
    Task::perform(
        async {
            let _ = tokio::task::spawn_blocking(|| std::thread::sleep(LEAVE)).await;
        },
        |_| Message::Gone,
    )
}
