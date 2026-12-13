use super::fake_executor::FakeExecutor;
use super::journal::{Applied, Outcome, apply};
use super::ledger::Ledger;
use crate::domain::{Adjustment, Change, Identity, IoClass};
use crate::persistence::fake_storage::FakeStorage;

fn eased(executor: &FakeExecutor) -> Applied {
    let adjustment = Adjustment {
        target: Identity {
            pid: 900,
            started: 1,
        },
        change: Change::IoPriority(IoClass::Idle),
    };
    let Ok(applied) = apply(executor, &adjustment) else {
        panic!("deveria aplicar")
    };
    applied
}

#[test]
fn recuperacao_sem_gravar_fica_pendente_ate_a_gravacao_voltar() {
    let (storage, executor) = (FakeStorage::default(), FakeExecutor::with_tasks(&[900]));
    let mut ledger = Ledger::open(&storage);
    assert!(ledger.record(eased(&executor)).is_ok());
    *storage.refuse.borrow_mut() = true;
    assert_eq!(ledger.recover(&executor), vec![Outcome::Restored]);
    assert!(ledger.pending());
    assert_eq!(Ledger::open(&storage).entries().len(), 1);
    *storage.refuse.borrow_mut() = false;
    assert!(ledger.recover(&executor).is_empty());
    assert!(!ledger.pending());
    assert!(Ledger::open(&storage).entries().is_empty());
}

#[test]
fn baixa_que_nao_foi_gravada_fica_pendente() {
    let (storage, executor) = (FakeStorage::default(), FakeExecutor::with_tasks(&[900]));
    let mut ledger = Ledger::open(&storage);
    let applied = eased(&executor);
    assert!(ledger.record(applied.clone()).is_ok());
    *storage.refuse.borrow_mut() = true;
    assert!(ledger.settle(&applied).is_err());
    assert!(ledger.pending());
}

#[test]
fn sem_ajustes_a_recuperacao_nao_depende_da_gravacao() {
    let (storage, executor) = (FakeStorage::default(), FakeExecutor::default());
    *storage.refuse.borrow_mut() = true;
    let mut ledger = Ledger::open(&storage);
    assert!(ledger.recover(&executor).is_empty());
    assert!(!ledger.pending());
}
