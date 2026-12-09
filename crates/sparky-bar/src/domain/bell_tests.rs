use super::bell::{Bell, bell, newest};
use crate::domain::bell_support::snapshot;

#[test]
fn sem_notificacoes_o_sino_fica_normal() {
    assert_eq!(bell(&snapshot(false, &[]), 0), Bell::Normal);
}

#[test]
fn notificacao_mais_nova_que_a_vista_marca_nao_lida() {
    assert_eq!(bell(&snapshot(false, &[3, 7]), 3), Bell::Unread);
    assert_eq!(bell(&snapshot(false, &[3, 7]), 7), Bell::Normal);
}

#[test]
fn nao_perturbe_mostra_so_o_traco_mesmo_com_nao_lidas() {
    assert_eq!(bell(&snapshot(true, &[5]), 0), Bell::Silenced);
    assert_eq!(bell(&snapshot(true, &[]), 0), Bell::Silenced);
}

#[test]
fn a_mais_nova_e_o_maior_id_e_sem_itens_e_zero() {
    assert_eq!(newest(&snapshot(false, &[9, 2, 4])), 9);
    assert_eq!(newest(&snapshot(false, &[])), 0);
}
