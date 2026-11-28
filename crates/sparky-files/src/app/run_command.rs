use iced::Task;
use sparky_ui::prompt;

use crate::app::commands::act;
use crate::app::keys::Command;
use crate::app::message::Message;
use crate::app::state::Files;
use crate::app::virtual_commands::virtual_command;
use crate::app::volumes;
use crate::domain::entry::Kind;

pub(super) fn run(files: &mut Files, command: Command) -> Task<Message> {
    if files.sidebar_page.is_some() {
        return virtual_command(files, command);
    }
    if files.blocks_in_trash(command) || files.blocks_in_search(command) {
        return Task::none();
    }
    files.notice = None;
    match command {
        Command::Search => files.begin_search(),
        Command::Filter => {
            files.begin_filter();
            prompt::focus()
        }
        Command::Create => {
            files.begin_create();
            prompt::focus()
        }
        Command::Rename => files.start_rename(),
        Command::Properties => files.show_properties(),
        Command::EditLocation => files.begin_location(),
        Command::NewFolder => prompt::select(files.begin_new(Kind::Directory)),
        Command::Quit => iced::exit(),
        Command::View(mode) => {
            files.change_view(mode);
            Task::none()
        }
        Command::Volume(index) => {
            let device = files.volumes.get(index).map(|volume| volume.path.clone());
            device.map_or_else(Task::none, |device| volumes::open(files, &device))
        }
        Command::UnmountCurrent => volumes::unmount_current(files),
        Command::Paste => files.paste(),
        Command::Extract => files.extract(),
        Command::Undo => files.undo(),
        Command::Refresh => {
            files.refresh();
            volumes::refresh(files)
        }
        other => {
            act(files, other);
            Task::none()
        }
    }
}
