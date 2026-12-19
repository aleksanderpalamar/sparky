use std::sync::Arc;

use sparky_ipc::SessionAction;

use super::message::Message;
use super::tray_test_support::{bar, messages};
use super::update::update;
use crate::domain::panel::PanelKind;
use crate::ports::fake::FakeSession;

#[test]
fn escolher_uma_opcao_fecha_o_painel_e_pede_a_acao_ao_sparky() {
    let mut bar = bar();
    let session = Arc::new(FakeSession::default());
    bar.attach_session(session.clone());
    messages(update(&mut bar, Message::Panel(PanelKind::Power)));
    assert!(
        bar.panels
            .open
            .is_some_and(|open| open.kind == PanelKind::Power)
    );

    messages(update(&mut bar, Message::Power(SessionAction::Reboot)));

    assert!(bar.panels.open.is_none());
    assert_eq!(session.asked(), [SessionAction::Reboot]);
}

#[test]
fn sem_conexao_com_o_sparky_a_opcao_so_fecha_o_painel() {
    let mut bar = bar();
    messages(update(&mut bar, Message::Panel(PanelKind::Power)));
    messages(update(&mut bar, Message::Power(SessionAction::Lock)));
    assert!(bar.panels.open.is_none());
}
