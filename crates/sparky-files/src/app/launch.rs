use iced::Task;
use iced_layershell::actions::IcedXdgWindowSettings;

use crate::app::message::Message;
use crate::app::shell::{self, Handler, Shell};
use crate::app::state::Files;
use crate::app::{boot, events, update};
use crate::view::style;

pub fn run() -> Result<(), iced_layershell::Error> {
    serve(
        boot::boot,
        style::APPLICATION_ID,
        libsparky::desk::window(
            style::APPLICATION_ID,
            (style::WINDOW_WIDTH as u32, style::WINDOW_HEIGHT as u32),
            style::MIN_SIZE,
        ),
        update::update,
    )
}

pub fn serve(
    boot: impl Fn() -> (Files, Task<Message>) + 'static,
    namespace: &'static str,
    window: IcedXdgWindowSettings,
    handler: Handler,
) -> Result<(), iced_layershell::Error> {
    let start = move || {
        let (files, task) = boot();
        shell::open(files, task, window, handler)
    };
    iced_layershell::build_pattern::daemon(
        start,
        move || namespace.to_owned(),
        shell::update,
        shell::view,
    )
    .title(shell::title)
    .subscription(|shell: &Shell| events::subscription(&shell.files))
    .theme(shell::theme)
    .style(sparky_ui::surface::transparent)
    .settings(libsparky::desk::settings())
    .run()
}
