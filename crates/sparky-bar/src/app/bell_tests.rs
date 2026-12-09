use super::{
    message::Message,
    tray_test_support::{bar, messages},
    update::update,
};
use crate::domain::{bell::Bell, bell_support::snapshot, panel::PanelKind};
use sparky_notifications::client::Event;

#[tokio::test]
async fn abrir_a_central_marca_como_visto_e_nova_notificacao_volta_a_marcar() {
    let mut bar = bar();
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[1, 2]))),
    );
    assert_eq!(bar.center.bell(), Bell::Unread);
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Clock)));
    assert_eq!(bar.center.bell(), Bell::Normal);
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[1, 2, 3]))),
    );
    assert_eq!(bar.center.bell(), Bell::Normal);
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Clock)));
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[1, 2, 3, 4]))),
    );
    assert_eq!(bar.center.bell(), Bell::Unread);
}

#[tokio::test]
async fn desligar_o_nao_perturbe_devolve_o_ponto_das_nao_lidas() {
    let mut bar = bar();
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(true, &[8]))),
    );
    assert_eq!(bar.center.bell(), Bell::Silenced);
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[8]))),
    );
    assert_eq!(bar.center.bell(), Bell::Unread);
}

#[tokio::test]
async fn outro_painel_nao_marca_como_visto() {
    let mut bar = bar();
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[1]))),
    );
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Audio)));
    assert_eq!(bar.center.bell(), Bell::Unread);
}

#[tokio::test]
async fn servico_reiniciado_nao_esconde_as_notificacoes_novas() {
    let mut bar = bar();
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[100]))),
    );
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Clock)));
    let _ = messages(update(&mut bar, Message::Panel(PanelKind::Clock)));
    assert_eq!(bar.center.bell(), Bell::Normal);
    let _ = update(
        &mut bar,
        Message::Notifications(Event::Unavailable("parado".to_owned())),
    );
    let _ = update(
        &mut bar,
        Message::Notifications(Event::State(snapshot(false, &[1]))),
    );
    assert_eq!(bar.center.bell(), Bell::Unread);
}
