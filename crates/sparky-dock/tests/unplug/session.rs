use std::{
    fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use super::fixture::{COMMAND, NAME};
use super::server::{Error, Server};
use super::{app, ready};

pub const APP_DIRECTORY: &str = "SPARKY_UNPLUG_APP";
pub const OUTPUTS: &str = "SPARKY_UNPLUG_OUTPUTS";
pub const LOG: &str = "events";
pub const REOPEN: &str = "reopen";
const PROTOCOL: &str = "protocol";

pub struct Session {
    server: Server,
    app: Child,
}

impl Session {
    pub fn start(scenario: &str, outputs: &str) -> Result<Self, Error> {
        let (server, _connection) = Server::connect(NAME, scenario)?;
        let directory = server.file("");
        let socket = ready::socket(&directory).ok_or("compositor sem socket")?;
        let app = Command::new(std::env::current_exe()?)
            .args(["--exact", app::NAME, "--nocapture"])
            .env(APP_DIRECTORY, &directory)
            .env(OUTPUTS, outputs)
            .env("WAYLAND_DEBUG", "1")
            .env("WAYLAND_DISPLAY", &socket)
            .env("XDG_RUNTIME_DIR", &directory)
            .env("XDG_CONFIG_HOME", &directory)
            .env("HOME", &directory)
            .env("ICED_BACKEND", "tiny-skia")
            .env_remove("DISPLAY")
            .stdout(Stdio::null())
            .stderr(fs::File::create(directory.join(PROTOCOL))?)
            .spawn()?;
        Ok(Self { server, app })
    }

    pub fn wait_for(&mut self, event: &str, times: usize) -> Result<(), Error> {
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(20) {
            if self.count(event) >= times {
                return Ok(());
            }
            if let Some(status) = self.app.try_wait()? {
                return Err(format!("app encerrou antes de {event}: {status}").into());
            }
            thread::sleep(Duration::from_millis(20));
        }
        Err(format!("app não registrou {event}").into())
    }

    pub fn send(&self, command: &str) -> Result<(), Error> {
        let path = self.server.file(COMMAND);
        let pending = self.server.file("command.tmp");
        fs::write(&pending, command)?;
        fs::rename(pending, &path)?;
        let started = Instant::now();
        while path.exists() && started.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_millis(5));
        }
        Ok(())
    }

    pub fn reopen(&self) -> Result<(), Error> {
        fs::write(self.server.file(REOPEN), "")?;
        Ok(())
    }

    pub fn protocol(&self) -> String {
        fs::read_to_string(self.server.file(PROTOCOL)).unwrap_or_default()
    }

    pub fn settle(&self) {
        thread::sleep(Duration::from_secs(1));
    }

    pub fn count(&self, event: &str) -> usize {
        fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .filter(|line| *line == event)
            .count()
    }

    fn log(&self) -> PathBuf {
        self.server.file(LOG)
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = self.app.kill();
        let _ = self.app.wait();
    }
}
