use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use nix::sys::signal::Signal;

use super::brain::Brain;
use super::lifetime::{Backend, Failure, Senses, run};
use super::{Server, Windows};
use crate::application::Observer;
use crate::domain::{Change, ChangeKind, Identity};
use crate::persistence::fake_storage::FakeStorage;
use crate::policy::Capabilities;
use crate::ports::{ExecError, Executor, Files, Storage};
use crate::protocol::{Reply, Request, Status, ask};
use crate::safety::Ledger;
use crate::safety::fake_executor::FakeExecutor;
use crate::telemetry::Collector;
use crate::telemetry::fake_files::FakeFiles;

pub const HOG: u32 = 900;
const LIMIT: Duration = Duration::from_secs(20);

type Hook = Box<dyn FnOnce() + Send>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Wrote(Change),
    Resumed,
}

pub struct Rig {
    pub executor: Mutex<FakeExecutor>,
    pub storage: Mutex<FakeStorage>,
    pub events: Mutex<Vec<Event>>,
    hook: Mutex<Option<Hook>>,
}

#[derive(Clone)]
pub struct Shared(pub Arc<Rig>);

struct Machine {
    files: FakeFiles,
    ticks: AtomicU64,
}

pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    pub fn new() -> Self {
        Self(Arc::new(Rig {
            executor: Mutex::new(FakeExecutor::with_tasks(&[HOG])),
            storage: Mutex::new(FakeStorage::default()),
            events: Mutex::new(Vec::new()),
            hook: Mutex::new(None),
        }))
    }

    pub fn after_first_write(&self, hook: impl FnOnce() + Send + 'static) {
        *lock(&self.0.hook) = Some(Box::new(hook));
    }

    pub fn nice(&self) -> Option<Change> {
        self.read(HOG, ChangeKind::Nice).ok()
    }

    pub fn registered(&self) -> usize {
        Ledger::open(self.clone()).entries().len()
    }

    pub fn run(
        &self,
        socket: &Path,
        wait: impl FnOnce() -> nix::Result<Signal>,
    ) -> Result<(), Failure> {
        let server = Server::bind(socket).map_err(Failure::Ledger)?;
        let settings = sparky_config::Resources {
            mode: sparky_config::ResourceMode::Adaptive,
            enabled: true,
            learning: false,
            notify: false,
            ..sparky_config::Resources::default()
        };
        let backend = Backend {
            executor: || self.clone(),
            storage: || Ok(self.clone()),
            capabilities: Capabilities {
                restore_nice: true,
                io_priority: true,
                affinity: true,
            },
            spare: Vec::new(),
        };
        let senses = || Senses {
            observer: Observer::new(Collector::new(machine())),
            brain: Brain::<Shared>::new(None, 0),
            windows: Windows::default(),
        };
        run(server, &settings, &backend, senses, wait)
    }
}

impl Executor for Shared {
    fn tasks(&self, target: Identity) -> Result<Vec<u32>, ExecError> {
        lock(&self.0.executor).tasks(target)
    }

    fn read(&self, task: u32, kind: ChangeKind) -> Result<Change, ExecError> {
        lock(&self.0.executor).read(task, kind)
    }

    fn write(&self, task: u32, change: &Change) -> Result<(), ExecError> {
        let outcome = lock(&self.0.executor).write(task, change);
        lock(&self.0.events).push(Event::Wrote(change.clone()));
        let hook = lock(&self.0.hook).take();
        if let Some(hook) = hook {
            hook();
            lock(&self.0.events).push(Event::Resumed);
        }
        outcome
    }
}

impl Storage for Shared {
    fn load(&self, name: &str) -> io::Result<Vec<u8>> {
        (&*lock(&self.0.storage)).load(name)
    }

    fn save(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        (&*lock(&self.0.storage)).save(name, bytes)
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        (&*lock(&self.0.storage)).rename(from, to)
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        (&*lock(&self.0.storage)).remove(name)
    }
}

fn stat(pid: u32, name: &str, parent: u32, ticks: u64) -> String {
    format!("{pid} ({name}) S {parent} 0 0 0 -1 0 0 0 0 0 {ticks} 0 0 0 20 0 1 0 1 0")
}

fn machine() -> Machine {
    Machine {
        files: FakeFiles::default()
            .with("/proc/stat", "cpu  900 0 0 100 0 0 0 0\n")
            .with(
                "/proc/pressure/cpu",
                "some avg10=40.00 avg60=40.00 avg300=40.00 total=1\n",
            )
            .with("/proc/1/stat", &stat(1, "systemd", 0, 1))
            .with("/proc/10/stat", &stat(10, "reaper", 1, 1))
            .with("/proc/11/stat", &stat(11, "jogo", 10, 1))
            .with("/proc/900/stat", ""),
        ticks: AtomicU64::new(1),
    }
}

impl Files for Machine {
    fn read(&self, path: &Path) -> io::Result<String> {
        if path == Path::new("/proc/900/stat") {
            let ticks = self.ticks.fetch_add(1000, Ordering::SeqCst);
            return Ok(stat(HOG, "rustc", 1, ticks));
        }
        self.files.read(path)
    }

    fn entries(&self, directory: &Path) -> io::Result<Vec<String>> {
        self.files.entries(directory)
    }
}

pub fn status_when(socket: &Path, ready: impl Fn(&Status) -> bool) -> Option<Status> {
    let deadline = Instant::now() + LIMIT;
    while Instant::now() < deadline {
        if let Ok(Reply::Status(status)) = ask(socket, Request::Status)
            && ready(&status)
        {
            return Some(status);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

pub fn socket(directory: &tempfile::TempDir) -> PathBuf {
    directory.path().join("resources.sock")
}
