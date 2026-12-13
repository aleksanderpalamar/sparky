use std::fs;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use sparky_resources::application::Observer;
use sparky_resources::application::hardware::fingerprint;
use sparky_resources::daemon::brain::Brain;
use sparky_resources::daemon::lifetime::{Backend, Senses, run};
use sparky_resources::daemon::{Server, Stop, Windows, follow};
use sparky_resources::persistence::Knowledge;
use sparky_resources::platform::obs::probe::ObsProbe;
use sparky_resources::platform::{DiskStorage, LinuxExecutor, LinuxFiles, Pkexec};
use sparky_resources::policy::Capabilities;
use sparky_resources::protocol::socket;
use sparky_resources::telemetry::{Collector, read_topology};

type SystemExecutor = LinuxExecutor<LinuxFiles, Option<Pkexec<LinuxFiles>>>;

fn main() -> ExitCode {
    let Some(path) = socket::from_env() else {
        eprintln!("sparky-resources: XDG_RUNTIME_DIR ausente ou inválido");
        return ExitCode::FAILURE;
    };
    let stop = match Stop::block() {
        Ok(stop) => stop,
        Err(error) => return failed("bloquear sinais", error),
    };
    let server = match Server::bind(&path) {
        Ok(server) => server,
        Err(error) => return failed("abrir o socket", error),
    };
    match run(server, &settings(), &backend(&path), senses, || stop.wait()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("sparky-resources: falha ao {failure}");
            ExitCode::FAILURE
        }
    }
}

fn failed(action: &str, error: impl std::fmt::Display) -> ExitCode {
    eprintln!("sparky-resources: falha ao {action}: {error}");
    ExitCode::FAILURE
}

fn senses() -> Senses<LinuxFiles, DiskStorage> {
    let windows = Windows::default();
    if let Some(compositor) = sparky_ipc::socket::from_env() {
        follow(compositor, windows.clone());
    }
    let collector = Collector::new(LinuxFiles);
    let hardware = fingerprint(&LinuxFiles, collector.system().gpu.measured().is_some());
    let knowledge = DiskStorage::from_env()
        .and_then(|directory| DiskStorage::open(directory).ok())
        .map(Knowledge::new);
    Senses {
        observer: Observer::new(collector).sensing(Box::new(ObsProbe::from_disk())),
        brain: Brain::new(knowledge, hardware),
        windows,
    }
}

fn backend(
    socket: &Path,
) -> Backend<impl Fn() -> SystemExecutor, impl Fn() -> io::Result<DiskStorage>> {
    Backend {
        executor: || LinuxExecutor::new(LinuxFiles, Pkexec::installed(LinuxFiles)),
        storage: || runtime(socket),
        capabilities: Capabilities {
            restore_nice: Pkexec::installed(LinuxFiles).is_some(),
            io_priority: true,
            affinity: true,
        },
        spare: read_topology(&LinuxFiles)
            .map(|topology| topology.last_core())
            .unwrap_or_default(),
    }
}

fn runtime(socket: &Path) -> io::Result<DiskStorage> {
    let parent = socket.parent().ok_or(io::ErrorKind::NotFound)?;
    DiskStorage::open(parent.join("sparky-resources"))
}

fn settings() -> sparky_config::Resources {
    let Ok(home) = std::env::var("HOME") else {
        return sparky_config::Resources::default();
    };
    let path = sparky_config::path(std::env::var("XDG_CONFIG_HOME").ok().as_deref(), &home);
    let Ok(text) = fs::read_to_string(path) else {
        return sparky_config::Resources::default();
    };
    match sparky_config::parse(&text) {
        Ok(config) => config.resources,
        Err(error) => {
            eprintln!("sparky-resources: {error}; usando o padrão seguro");
            sparky_config::Resources::default()
        }
    }
}
