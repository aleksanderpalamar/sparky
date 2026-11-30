use std::{env, fs, fs::OpenOptions, io::Write, path::PathBuf, time::Duration};

use iced::widget::text;
use iced::{Element, Subscription, Task, time, window};
use iced_layershell::reexport::{
    Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};
use iced_layershell::settings::{LayerShellSettings, Settings, StartMode};
use iced_layershell::to_layer_message;

use super::session::{APP_DIRECTORY, LOG, OUTPUTS, REOPEN};

pub const NAME: &str = "app::layer_app";

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    Opened(window::Id),
    Closed(window::Id),
    Tick,
}

struct Probe {
    windows: Vec<(window::Id, String)>,
    directory: PathBuf,
}

impl Probe {
    fn label(&self, window: window::Id) -> &str {
        self.windows
            .iter()
            .find(|(id, _)| *id == window)
            .map_or("other", |(_, label)| label.as_str())
    }

    fn record(&self, event: &str, window: window::Id) {
        let line = format!("{event}:{}", self.label(window));
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.directory.join(LOG))
            .and_then(|mut file| writeln!(file, "{line}"));
        if let Err(error) = written {
            eprintln!("registro falhou: {error}");
        }
    }

    fn open(&mut self, label: &str) -> Task<Message> {
        let id = window::Id::unique();
        self.windows.push((id, label.to_owned()));
        Task::done(Message::NewLayerShell {
            settings: layer(label),
            id,
        })
    }
}

#[test]
fn layer_app() -> Result<(), iced_layershell::Error> {
    let Some(directory) = env::var_os(APP_DIRECTORY) else {
        return Ok(());
    };
    let directory = PathBuf::from(directory);
    iced_layershell::build_pattern::daemon(move || boot(directory.clone()), namespace, update, view)
        .subscription(subscription)
        .settings(Settings {
            layer_settings: LayerShellSettings {
                start_mode: StartMode::Background,
                ..LayerShellSettings::default()
            },
            ..Settings::default()
        })
        .run()
}

fn boot(directory: PathBuf) -> (Probe, Task<Message>) {
    let mut probe = Probe {
        windows: Vec::new(),
        directory,
    };
    let labels = env::var(OUTPUTS).unwrap_or_default();
    let tasks: Vec<_> = labels.split(',').map(|label| probe.open(label)).collect();
    (probe, Task::batch(tasks))
}

fn layer(label: &str) -> NewLayerShellSettings {
    let output_option = match label {
        "dock" => OutputOption::Active,
        name => OutputOption::OutputName(name.to_owned()),
    };
    NewLayerShellSettings {
        size: Some((200, 40)),
        layer: Layer::Top,
        anchor: Anchor::Bottom,
        exclusive_zone: None,
        margin: None,
        keyboard_interactivity: KeyboardInteractivity::None,
        output_option,
        events_transparent: false,
        namespace: Some(NAME.to_owned()),
    }
}

fn namespace() -> String {
    NAME.to_owned()
}

fn update(probe: &mut Probe, message: Message) -> Task<Message> {
    match message {
        Message::Opened(window) => probe.record("opened", window),
        Message::Closed(window) => probe.record("closed", window),
        Message::Tick if fs::remove_file(probe.directory.join(REOPEN)).is_ok() => {
            return probe.open("dock");
        }
        _ => {}
    }
    Task::none()
}

fn view(_probe: &Probe, _window: window::Id) -> Element<'_, Message> {
    text("dock").into()
}

fn subscription(_probe: &Probe) -> Subscription<Message> {
    Subscription::batch([
        window::open_events().map(Message::Opened),
        window::close_events().map(Message::Closed),
        time::every(Duration::from_millis(50)).map(|_| Message::Tick),
    ])
}
