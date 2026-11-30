use std::{env, fs::OpenOptions, io::Write, path::PathBuf};

use iced::widget::text;
use iced::{Element, Subscription, Task, window};
use iced_layershell::reexport::{
    Anchor, KeyboardInteractivity, Layer, NewLayerShellSettings, OutputOption,
};
use iced_layershell::settings::{LayerShellSettings, Settings, StartMode};
use iced_layershell::to_layer_message;

use super::session::{APP_DIRECTORY, LOG};

pub const NAME: &str = "app::layer_app";

#[to_layer_message(multi)]
#[derive(Debug, Clone)]
pub enum Message {
    Opened(window::Id),
    Closed(window::Id),
}

struct Probe {
    window: window::Id,
    log: PathBuf,
}

impl Probe {
    fn record(&self, event: &str) {
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log)
            .and_then(|mut file| writeln!(file, "{event}"));
        if let Err(error) = written {
            eprintln!("registro falhou: {error}");
        }
    }
}

#[test]
fn layer_app() -> Result<(), iced_layershell::Error> {
    let Some(directory) = env::var_os(APP_DIRECTORY) else {
        return Ok(());
    };
    let log = PathBuf::from(directory).join(LOG);
    iced_layershell::build_pattern::daemon(move || boot(log.clone()), namespace, update, view)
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

fn boot(log: PathBuf) -> (Probe, Task<Message>) {
    let window = window::Id::unique();
    let settings = NewLayerShellSettings {
        size: Some((200, 40)),
        layer: Layer::Top,
        anchor: Anchor::Bottom,
        exclusive_zone: None,
        margin: None,
        keyboard_interactivity: KeyboardInteractivity::None,
        output_option: OutputOption::Active,
        events_transparent: false,
        namespace: Some(NAME.to_owned()),
    };
    let task = Task::done(Message::NewLayerShell {
        settings,
        id: window,
    });
    (Probe { window, log }, task)
}

fn namespace() -> String {
    NAME.to_owned()
}

fn update(probe: &mut Probe, message: Message) -> Task<Message> {
    match message {
        Message::Opened(window) if window == probe.window => probe.record("opened"),
        Message::Closed(window) if window == probe.window => probe.record("closed"),
        Message::Closed(_) => probe.record("closed-other"),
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
    ])
}
