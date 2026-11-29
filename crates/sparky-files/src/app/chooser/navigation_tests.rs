use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::test_support::{abrir, caminhos, cena, mandar};
use crate::app::message::Message;

#[test]
fn seletor_volta_e_avanca_pelo_historico_com_alt_e_setas() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    let fotos = cena.work().join("Fotos");
    cena.files.go(fotos.clone());
    mandar(
        &mut cena,
        Message::Key(Key::Named(Named::ArrowLeft), Modifiers::ALT),
    );
    assert_eq!(cena.files.location, cena.work());
    mandar(
        &mut cena,
        Message::Key(Key::Named(Named::ArrowRight), Modifiers::ALT),
    );
    assert_eq!(cena.files.location, fotos);
}

#[test]
fn seletor_edita_o_caminho_com_ctrl_l() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    mandar(
        &mut cena,
        Message::Key(Key::Character("l".into()), Modifiers::CTRL),
    );
    mandar(&mut cena, Message::Typed("Fotos".to_owned()));
    mandar(&mut cena, Message::Submit);
    assert_eq!(cena.files.location, cena.work().join("Fotos"));
}

#[test]
fn seletor_nao_abre_uri_de_rede_digitada() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    mandar(
        &mut cena,
        Message::Key(Key::Character("l".into()), Modifiers::CTRL),
    );
    mandar(&mut cena, Message::Typed("smb://nas/fotos".to_owned()));
    mandar(&mut cena, Message::Submit);
    assert_eq!(cena.files.network_pending, None);
    assert!(cena.files.notice.is_some());
}

#[test]
fn seletor_nao_abre_pasta_em_nova_aba_nem_janela() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    cena.files.listing.select_name("Fotos");
    for modifiers in [Modifiers::CTRL, Modifiers::SHIFT] {
        mandar(&mut cena, Message::Key(Key::Named(Named::Enter), modifiers));
    }
    assert_eq!(cena.files.tabs.len(), 1);
    assert!(cena.janelas().is_empty());
}

#[test]
fn seletor_aceita_shift_e_setas_para_marcar_intervalo() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    cena.files.listing.first();
    mandar(
        &mut cena,
        Message::Key(Key::Named(Named::ArrowDown), Modifiers::SHIFT),
    );
    assert_eq!(cena.files.listing.marked_count(), 2);
}

#[test]
fn seletor_aceita_o_zoom_pelo_teclado() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    mandar(
        &mut cena,
        Message::Key(Key::Character("=".into()), Modifiers::CTRL),
    );
    assert_eq!(cena.files.zooms.grid, 125);
}

#[test]
fn seletor_no_modo_prefixo_nao_aceita_com_a_letra_l() {
    let (mut cena, respostas) = cena(abrir(), Vec::new());
    cena.files.typing = crate::domain::typing::Typing::Prefix;
    cena.files.listing.first();
    mandar(
        &mut cena,
        Message::Key(Key::Character("l".into()), Modifiers::empty()),
    );
    assert!(caminhos(&respostas).is_empty());
}
