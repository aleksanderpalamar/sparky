use std::fs;
use std::io;
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use sparky_resources::domain::{Adjustment, Change, ChangeKind, Identity, IoClass};
use sparky_resources::platform::{DiskStorage, LinuxExecutor, LinuxFiles, Pkexec};
use sparky_resources::ports::Executor;
use sparky_resources::safety::{Ledger, apply};

const LIMIT: Duration = Duration::from_secs(30);
const SETTINGS: &str = "[resources]\nenabled = false\nlearning = false\nnotify = false\n";

struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

impl Running {
    fn stop(&mut self, signal: Signal) -> io::Result<ExitStatus> {
        let pid = i32::try_from(self.0.id()).map_err(io::Error::other)?;
        kill(Pid::from_raw(pid), signal)?;
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline {
            if let Some(status) = self.0.try_wait()? {
                return Ok(status);
            }
            thread::sleep(Duration::from_millis(10));
        }
        Err(io::ErrorKind::TimedOut.into())
    }
}

struct Session {
    root: tempfile::TempDir,
    systemd: UnixDatagram,
}

impl Session {
    fn new() -> io::Result<Self> {
        let root = tempfile::tempdir()?;
        fs::create_dir_all(root.path().join("config/sparky"))?;
        fs::write(root.path().join("config/sparky/sparky.toml"), SETTINGS)?;
        let systemd = UnixDatagram::bind(root.path().join("notify"))?;
        systemd.set_read_timeout(Some(LIMIT))?;
        Ok(Self { root, systemd })
    }

    fn registry(&self) -> PathBuf {
        self.root.path().join("sparky-resources")
    }

    fn socket(&self) -> PathBuf {
        self.root.path().join("sparky-resources.sock")
    }

    fn start(&self) -> io::Result<Running> {
        let root = self.root.path();
        let running = Command::new(env!("CARGO_BIN_EXE_sparky-resources"))
            .env_clear()
            .env("HOME", root)
            .env("XDG_RUNTIME_DIR", root)
            .env("XDG_CONFIG_HOME", root.join("config"))
            .env("XDG_STATE_HOME", root.join("state"))
            .env("NOTIFY_SOCKET", root.join("notify"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(Running)?;
        self.await_ready()?;
        Ok(running)
    }

    fn await_ready(&self) -> io::Result<()> {
        let mut buffer = [0; 64];
        loop {
            let read = self.systemd.recv(&mut buffer)?;
            if &buffer[..read] == b"READY=1" {
                return Ok(());
            }
        }
    }
}

fn target() -> io::Result<(Running, Identity)> {
    let child = Command::new("cat")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map(Running)?;
    let pid = child.0.id();
    let stat = fs::read_to_string(format!("/proc/{pid}/stat"))?;
    let started = sparky_hardware::process::parse_stat(&stat)
        .ok_or(io::ErrorKind::InvalidData)?
        .started;
    Ok((child, Identity { pid, started }))
}

#[test]
fn sinais_de_parada_encerram_com_sucesso_e_removem_o_socket() -> io::Result<()> {
    for signal in [Signal::SIGTERM, Signal::SIGINT, Signal::SIGHUP] {
        let session = Session::new()?;
        let mut service = session.start()?;
        assert!(session.socket().exists(), "{signal}");
        assert_eq!(service.stop(signal)?.code(), Some(0), "{signal}");
        assert!(!session.socket().exists(), "{signal}");
    }
    Ok(())
}

#[test]
fn ajuste_deixado_por_uma_queda_e_desfeito_no_processo_real() -> io::Result<()> {
    let session = Session::new()?;
    let (_child, target) = target()?;
    let executor = LinuxExecutor::new(LinuxFiles, None::<Pkexec<LinuxFiles>>);
    let before = executor.read(target.pid, ChangeKind::IoPriority);
    let adjustment = Adjustment {
        target,
        change: Change::IoPriority(IoClass::BestEffort(7)),
    };
    let applied =
        apply(&executor, &adjustment).map_err(|error| io::Error::other(format!("{error:?}")))?;
    assert_ne!(executor.read(target.pid, ChangeKind::IoPriority), before);
    Ledger::open(DiskStorage::open(session.registry())?).record(applied)?;
    let mut service = session.start()?;
    assert_eq!(executor.read(target.pid, ChangeKind::IoPriority), before);
    assert_eq!(service.stop(Signal::SIGTERM)?.code(), Some(0));
    assert!(!Ledger::open(DiskStorage::open(session.registry())?).pending());
    Ok(())
}

#[test]
fn registro_ilegivel_encerra_com_falha_e_fica_intacto() -> io::Result<()> {
    let session = Session::new()?;
    fs::create_dir_all(session.registry())?;
    let registry = session.registry().join("applied.json");
    fs::write(&registry, b"{quebrado")?;
    let mut service = session.start()?;
    assert_eq!(service.stop(Signal::SIGTERM)?.code(), Some(1));
    assert_eq!(fs::read(&registry)?, b"{quebrado");
    assert!(!session.socket().exists());
    Ok(())
}
