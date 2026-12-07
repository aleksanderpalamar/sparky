use iced::keyboard::{Key, Modifiers, key::Named};

use super::message::Message;
use super::test_scene::Cena;

#[test]
fn abrir_o_gerenciador_nao_seleciona_nenhum_item() {
    let cena = Cena::nova();
    assert!(!cena.files.listing.is_empty());
    assert_eq!(cena.files.listing.cursor(), None);
    assert_eq!(cena.selecionado(), None);
}

#[test]
fn entrar_numa_pasta_nao_seleciona_nenhum_item() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("Fotos");
    let Some(indice) = cena.files.listing.cursor() else {
        panic!("pasta Fotos ausente");
    };
    cena.mandar(Message::Activated(indice));
    assert!(cena.files.location.ends_with("Fotos"));
    assert_eq!(cena.files.listing.cursor(), None);
}

#[test]
fn sem_selecao_enter_nao_abre_nada_e_a_seta_seleciona_o_primeiro() {
    let mut cena = Cena::nova();
    let local = cena.files.location.clone();
    cena.mandar(Message::Key(Key::Named(Named::Enter), Modifiers::empty()));
    assert_eq!(cena.files.location, local);
    assert_eq!(cena.selecionado(), None);
    cena.mandar(Message::Key(
        Key::Named(Named::ArrowDown),
        Modifiers::empty(),
    ));
    assert_eq!(cena.files.listing.cursor(), Some(0));
}
