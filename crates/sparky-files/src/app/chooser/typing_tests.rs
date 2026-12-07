use std::fs;

use iced::keyboard::{Key, Modifiers};

use super::test_support::{abrir, cena, indice, mandar};
use crate::app::message::Message;
use crate::app::state::Mode;
use crate::domain::typing::Typing;

#[test]
fn prefixo_no_seletor_rola_ate_o_item_escolhido() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    for numero in 0..30 {
        assert!(fs::write(cena.work().join(format!("a{numero:02}.txt")), "").is_ok());
    }
    assert!(fs::write(cena.work().join("zeta.txt"), "").is_ok());
    cena.files.refresh();
    cena.files.typing = Typing::Prefix;
    cena.files.viewport = sparky_ui::viewport::Viewport::new(1);
    mandar(
        &mut cena,
        Message::Key(Key::Character("z".into()), Modifiers::empty()),
    );
    let alvo = indice(&cena, "zeta.txt");
    assert_eq!(cena.files.listing.cursor(), Some(alvo));
    assert_eq!(cena.files.viewport.top(), alvo / cena.files.layout.columns);
}

#[test]
fn modo_buscar_nao_abre_busca_no_seletor() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    cena.files.typing = Typing::Search;
    mandar(
        &mut cena,
        Message::Key(Key::Character("n".into()), Modifiers::empty()),
    );
    assert_ne!(cena.files.mode, Mode::Search);
    assert!(cena.files.search.is_none());
}
