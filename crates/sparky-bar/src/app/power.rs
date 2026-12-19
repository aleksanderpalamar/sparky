use iced::Task;
use sparky_ipc::SessionAction;

use crate::app::{message::Message, panel_actions, state::Bar};

pub fn choose(bar: &mut Bar, action: SessionAction) -> Task<Message> {
    let close = panel_actions::close(bar);
    if let Err(error) = bar.leave(action) {
        eprintln!("sparky-bar: o sparky recusou a ação de sessão {action:?}: {error}");
    }
    close
}
