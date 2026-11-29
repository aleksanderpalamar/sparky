use iced::Task;
use sparky_ui::prompt;

use crate::app::commands::act;
use crate::app::keys::Command;
use crate::app::message::Message;
use crate::app::state::Files;
use crate::app::virtual_commands::virtual_command;
use crate::app::volumes;
use crate::domain::entry::Kind;
use crate::domain::grid::ViewMode;

pub(super) fn run(files: &mut Files, command: Command) -> Task<Message> {
    if files.sidebar_page.is_some() {
        return virtual_command(files, command);
    }
    if files.blocks_in_trash(command) || files.blocks_in_search(command) {
        return Task::none();
    }
    files.notice = None;
    match command {
        Command::Open => files.open_selected(),
        Command::Right if files.view_mode == ViewMode::List => files.open_selected(),
        Command::Search => files.begin_search(),
        Command::Filter => files.begin_filter(),
        Command::Create => files.begin_create(),
        Command::Rename => files.start_rename(),
        Command::Properties => files.show_properties(),
        Command::Back => files.back(),
        Command::Forward => files.forward(),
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
