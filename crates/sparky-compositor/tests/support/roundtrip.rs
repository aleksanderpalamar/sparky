use std::{
    thread,
    time::{Duration, Instant},
};

use super::server::Error;

pub fn wait<T>(
    queue: &mut wayland_client::EventQueue<T>,
    state: &mut T,
    ready: impl Fn(&T) -> bool,
    missing: &str,
) -> Result<(), Error> {
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(3) {
        queue.roundtrip(state)?;
        if ready(state) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(10));
    }
    Err(missing.into())
}
