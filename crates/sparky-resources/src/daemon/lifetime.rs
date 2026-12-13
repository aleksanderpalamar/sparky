use std::fmt::{self, Display, Formatter};
use std::fs;
use std::io;
use std::sync::{Arc, Mutex};
use std::thread;

use nix::sys::signal::Signal;

use super::brain::Brain;
use super::conduct::Orchestra;
use super::forgetting::Forgetting;
use super::notify::notify;
use super::{Server, Service, Windows, sample_forever};
use crate::application::{Fault, Observer};
use crate::orchestration::Conductor;
use crate::policy::Capabilities;
use crate::ports::{Executor, Files, Storage};
use crate::safety::{Ledger, Outcome};

pub struct Backend<X, T> {
    pub executor: X,
    pub storage: T,
    pub capabilities: Capabilities,
    pub spare: Vec<u32>,
}

pub struct Senses<F, S> {
    pub observer: Observer<F>,
    pub brain: Brain<S>,
    pub windows: Windows,
}

#[derive(Debug)]
pub enum Failure {
    Ledger(io::Error),
    Signal(nix::Error),
    Unrestored,
}

impl Display for Failure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ledger(error) => write!(formatter, "abrir o registro de ajustes: {error}"),
            Self::Signal(error) => write!(formatter, "esperar sinais: {error}"),
            Self::Unrestored => formatter.write_str("encerrar: restauração não confirmada"),
        }
    }
}

impl<E, L, X, T> Backend<X, T>
where
    E: Executor,
    L: Storage,
    X: Fn() -> E,
    T: Fn() -> io::Result<L>,
{
    fn recover(&self) -> io::Result<(Ledger<L>, bool)> {
        let mut ledger = Ledger::open((self.storage)()?);
        let outcomes = ledger.recover(&(self.executor)());
        let restored = !outcomes.contains(&Outcome::Unconfirmed) && !ledger.pending();
        Ok((ledger, restored))
    }

    fn orchestra(&self, ledger: Ledger<L>) -> Orchestra<E, L> {
        Orchestra::new(Conductor::new(
            (self.executor)(),
            ledger,
            self.capabilities,
            self.spare.clone(),
        ))
    }

    fn recover_at_exit(&self) -> bool {
        match self.recover() {
            Ok((_, restored)) => restored,
            Err(error) => {
                eprintln!("sparky-resources: falha ao abrir o registro de ajustes: {error}");
                false
            }
        }
    }
}

pub fn run<F, S, E, L, X, T>(
    server: Server,
    settings: &sparky_config::Resources,
    backend: &Backend<X, T>,
    senses: impl FnOnce() -> Senses<F, S>,
    wait: impl FnOnce() -> nix::Result<Signal>,
) -> Result<(), Failure>
where
    F: Files + Send + 'static,
    S: Storage + Send + 'static,
    E: Executor + Send + 'static,
    L: Storage + Send + 'static,
    X: Fn() -> E,
    T: Fn() -> io::Result<L>,
{
    let (ledger, restored) = backend.recover().map_err(Failure::Ledger)?;
    let service = Arc::new(Mutex::new(prepared(settings, restored)));
    let senses = senses();
    let forgetting = Arc::new(Forgetting::default());
    let worker = sample_forever(
        senses.observer,
        senses.brain,
        backend.orchestra(ledger),
        senses.windows,
        Arc::clone(&service),
        Arc::clone(&forgetting),
    );
    forgetting.wake_with(worker.thread().clone());
    let socket = server.path().to_owned();
    thread::spawn(move || server.serve(&service, &forgetting));
    notify("READY=1");
    let signal = wait();
    let restored = worker
        .finish()
        .unwrap_or_else(|_| backend.recover_at_exit());
    let _ = fs::remove_file(&socket);
    signal.map_err(Failure::Signal)?;
    match restored {
        true => Ok(()),
        false => Err(Failure::Unrestored),
    }
}

fn prepared(settings: &sparky_config::Resources, restored: bool) -> Service {
    let mut service = Service::default();
    if !restored {
        service.failed(Fault::RestoreUnconfirmed);
    }
    service.configure(settings);
    service.ready();
    service
}
