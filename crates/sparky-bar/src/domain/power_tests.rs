use sparky_ipc::SessionAction;

use super::indicator::Role;
use super::power::{CHOICES, slot};

#[test]
fn o_painel_oferece_as_cinco_opcoes_na_ordem_pedida() {
    let actions: Vec<_> = CHOICES.iter().map(|choice| choice.action).collect();
    assert_eq!(
        actions,
        [
            SessionAction::Lock,
            SessionAction::Suspend,
            SessionAction::Logout,
            SessionAction::Reboot,
            SessionAction::Poweroff,
        ]
    );
}

#[test]
fn o_botao_de_energia_fica_logo_depois_do_volume() {
    let roles = [Role::Network, Role::Audio, Role::Bluetooth];
    assert_eq!(slot(&roles), 2);
}

#[test]
fn sem_volume_o_botao_de_energia_fica_no_fim() {
    let roles = [Role::Network, Role::Bluetooth];
    assert_eq!(slot(&roles), 2);
    assert_eq!(slot(&[]), 0);
}
