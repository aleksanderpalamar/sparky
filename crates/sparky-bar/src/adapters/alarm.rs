use std::process::Command;
use std::thread;

use crate::ports::alarm::{Alarm, Ring};

const SOUND: &str = "/usr/share/sounds/freedesktop/stereo/complete.oga";
const ICON: &str = "sparky-pomodoro-symbolic";

pub struct SystemAlarm;

impl Alarm for SystemAlarm {
    fn ring(&self, ring: Ring) {
        thread::spawn(move || {
            notify(&ring);
            if ring.sound {
                run(Command::new("paplay").arg(SOUND));
            }
        });
    }
}

fn notify(ring: &Ring) {
    run(Command::new("notify-send")
        .arg("--app-name=Pomodoro")
        .arg(format!("--icon={ICON}"))
        .arg(&ring.title)
        .arg(&ring.body));
}

fn run(command: &mut Command) {
    let program = command.get_program().to_string_lossy().into_owned();
    match command.status() {
        Ok(status) if status.success() => {}
        Ok(status) => eprintln!("sparky-bar: {program} terminou com {status}"),
        Err(error) => eprintln!("sparky-bar: {program}: {error}"),
    }
}
