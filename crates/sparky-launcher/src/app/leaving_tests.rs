use crate::app::message::Message;
use crate::app::test_support::{Memory, launcher};
use crate::app::update::update;

#[test]
fn esc_comeca_a_saida_em_vez_de_fechar_na_hora() {
    let mut launcher = launcher(&["Firefox"], &Memory::default());
    assert!(!launcher.leaving);
    let _ = update(&mut launcher, Message::Close);
    assert!(launcher.leaving);
}

#[test]
fn clicar_fora_tambem_sai_com_animacao() {
    let mut launcher = launcher(&["Firefox"], &Memory::default());
    let _ = update(&mut launcher, Message::Outside);
    assert!(launcher.leaving);
}

#[test]
fn saindo_ignora_o_que_for_digitado() {
    let mut launcher = launcher(&["Firefox", "Kitty"], &Memory::default());
    let _ = update(&mut launcher, Message::Close);
    let _ = update(&mut launcher, Message::TypeAhead("k".to_owned()));
    assert_eq!(launcher.query, "");
}
