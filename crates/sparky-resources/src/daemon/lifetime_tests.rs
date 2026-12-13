use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use nix::errno::Errno;
use nix::sys::signal::Signal;

use super::lifetime::Failure;
use super::lifetime_support::{Event, HOG, Shared, lock, socket, status_when};
use crate::domain::{Adjustment, Change, Identity, ServiceState};
use crate::ports::ExecError;
use crate::safety::{Ledger, apply};

const NORMAL: Change = Change::Nice(0);
const EASED: Change = Change::Nice(10);
const LIMIT: Duration = Duration::from_secs(20);

fn left_behind(rig: &Shared) {
    let adjustment = Adjustment {
        target: Identity {
            pid: HOG,
            started: 1,
        },
        change: EASED,
    };
    let Ok(applied) = apply(rig, &adjustment) else {
        panic!("deveria aplicar")
    };
    assert!(Ledger::open(rig.clone()).record(applied).is_ok());
    assert_eq!(rig.nice(), Some(EASED));
}

#[test]
fn sinal_desfaz_o_ajuste_ativo_e_encerra_com_sucesso() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        assert!(status_when(&path, |status| status.adjusting).is_some());
        assert_eq!(rig.nice(), Some(EASED));
        assert_eq!(rig.registered(), 1);
        Ok(Signal::SIGTERM)
    });
    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(rig.nice(), Some(NORMAL));
    assert_eq!(rig.registered(), 0);
    assert!(!path.exists());
    Ok(())
}

#[test]
fn parada_durante_a_aplicacao_termina_com_o_rollback() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let (entered, inside) = channel();
    let (release, released) = channel();
    rig.after_first_write(move || {
        let _ = entered.send(());
        let _ = released.recv_timeout(LIMIT);
    });
    let outcome = rig.run(&socket(&directory), || {
        assert!(inside.recv_timeout(LIMIT).is_ok());
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            release.send(())
        });
        Ok(Signal::SIGTERM)
    });
    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(
        *lock(&rig.0.events),
        vec![Event::Wrote(EASED), Event::Resumed, Event::Wrote(NORMAL)]
    );
    assert_eq!(rig.registered(), 0);
    Ok(())
}

#[test]
fn rollback_que_falha_encerra_com_erro_e_conserva_a_entrada() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        assert!(status_when(&path, |status| status.adjusting).is_some());
        *lock(&rig.0.executor).tasks_error.borrow_mut() = Some(ExecError::Failed);
        Ok(Signal::SIGTERM)
    });
    assert!(matches!(outcome, Err(Failure::Unrestored)), "{outcome:?}");
    assert_eq!(rig.registered(), 1);
    assert!(!path.exists());
    Ok(())
}

#[test]
fn gravacao_que_falha_no_encerramento_sai_com_erro() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        assert!(status_when(&path, |status| status.adjusting).is_some());
        *lock(&rig.0.storage).refuse.borrow_mut() = true;
        Ok(Signal::SIGTERM)
    });
    assert!(matches!(outcome, Err(Failure::Unrestored)), "{outcome:?}");
    assert_eq!(rig.nice(), Some(NORMAL));
    assert_eq!(rig.registered(), 1);
    Ok(())
}

#[test]
fn worker_que_morre_tem_o_ajuste_desfeito_no_encerramento() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let (entered, inside) = channel();
    rig.after_first_write(move || {
        let _ = entered.send(());
        panic!("queda simulada do worker")
    });
    let outcome = rig.run(&socket(&directory), || {
        assert!(inside.recv_timeout(LIMIT).is_ok());
        Ok(Signal::SIGTERM)
    });
    assert!(outcome.is_ok(), "{outcome:?}");
    assert_eq!(
        *lock(&rig.0.events),
        vec![Event::Wrote(EASED), Event::Wrote(NORMAL)]
    );
    assert_eq!(rig.registered(), 0);
    Ok(())
}

#[test]
fn ajuste_de_uma_queda_anterior_e_desfeito_ao_iniciar() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    left_behind(&rig);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        assert_eq!(rig.nice(), Some(NORMAL));
        assert_eq!(rig.registered(), 0);
        Ok(Signal::SIGTERM)
    });
    assert!(outcome.is_ok(), "{outcome:?}");
    Ok(())
}

#[test]
fn recuperacao_pendente_inicia_em_modo_seguro_e_encerra_com_erro() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    left_behind(&rig);
    *lock(&rig.0.executor).tasks_error.borrow_mut() = Some(ExecError::Failed);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        let status = status_when(&path, |_| true);
        assert_eq!(status.map(|status| status.state), Some(ServiceState::Safe));
        Ok(Signal::SIGTERM)
    });
    assert!(matches!(outcome, Err(Failure::Unrestored)), "{outcome:?}");
    assert_eq!(rig.registered(), 1);
    Ok(())
}

#[test]
fn registro_ilegivel_inicia_em_modo_seguro_e_fica_intacto() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let damaged = ("applied.json".to_owned(), b"{quebrado".to_vec());
    lock(&rig.0.storage)
        .files
        .borrow_mut()
        .extend([damaged.clone()]);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        let status = status_when(&path, |_| true);
        assert_eq!(status.map(|status| status.state), Some(ServiceState::Safe));
        Ok(Signal::SIGTERM)
    });
    assert!(matches!(outcome, Err(Failure::Unrestored)), "{outcome:?}");
    let files = lock(&rig.0.storage).files.borrow().clone();
    assert_eq!(files.into_iter().collect::<Vec<_>>(), vec![damaged]);
    Ok(())
}

#[test]
fn erro_ao_esperar_o_sinal_ainda_desfaz_o_ajuste() -> std::io::Result<()> {
    let (rig, directory) = (Shared::new(), tempfile::tempdir()?);
    let path = socket(&directory);
    let outcome = rig.run(&path, || {
        assert!(status_when(&path, |status| status.adjusting).is_some());
        Err(Errno::EINTR)
    });
    assert!(matches!(outcome, Err(Failure::Signal(Errno::EINTR))));
    assert_eq!(rig.nice(), Some(NORMAL));
    assert_eq!(rig.registered(), 0);
    Ok(())
}
