use std::{env, fs, path::PathBuf, time::Duration};

use smithay::output::Output;
use smithay::reexports::wayland_server::backend::GlobalId;
use sparky_compositor::state::Sparky;

use super::{compositor, ready, server};

pub use super::server::Error;

pub const NAME: &str = "fixture::unplug_server";
pub const COMMAND: &str = "command";

type Monitor = Option<(Output, GlobalId)>;

#[test]
fn unplug_server() -> Result<(), Error> {
    let Some(directory) = env::var_os(server::DIRECTORY) else {
        return Ok(());
    };
    let (mut event_loop, mut state) = compositor::start()?;
    let mut monitor = Some(compositor::attach_monitor(&mut state, "A", 0));
    let _other = (env::var(server::SCENARIO).as_deref() == Ok("two"))
        .then(|| compositor::attach_monitor(&mut state, "B", 800));
    let directory = PathBuf::from(directory);
    ready::publish(&directory, &state.socket_name)?;
    loop {
        if let Ok(text) = fs::read_to_string(directory.join(COMMAND)) {
            run(&mut state, &mut monitor, text.trim());
            fs::remove_file(directory.join(COMMAND))?;
        }
        event_loop.dispatch(Duration::from_millis(5), &mut state)?;
        state.after_dispatch();
    }
}

fn run(state: &mut Sparky, monitor: &mut Monitor, command: &str) {
    match command {
        "close" => {
            if let Some((output, _)) = monitor.as_ref() {
                state.retire_output(output);
            }
        }
        "unplug" => {
            if let Some((output, global)) = monitor.take() {
                state.retire_output(&output);
                state.display_handle.remove_global::<Sparky>(global);
            }
        }
        "plug" if monitor.is_none() => {
            *monitor = Some(compositor::attach_monitor(state, "A", 0));
        }
        _ => return,
    }
    state.sync_outputs();
    state.relayout();
}
