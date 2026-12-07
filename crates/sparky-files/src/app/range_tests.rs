use std::fs;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::grid::ViewMode;

fn cena() -> Cena {
    let mut cena = Cena::nova();
    for nome in ["b.txt", "c.txt", "d.txt"] {
        assert!(fs::write(cena.work().join(nome), "x").is_ok());
    }
    cena.files.refresh();
    cena.files.change_view(ViewMode::List);
    cena
}

fn shift(cena: &mut Cena, named: Named) {
    cena.mandar(Message::Key(Key::Named(named), Modifiers::SHIFT));
}

fn escolhidos(cena: &Cena) -> Vec<String> {
    let mut nomes = cena.files.listing.chosen();
    nomes.sort();
    nomes
}

#[test]
fn shift_e_setas_marcam_o_intervalo_e_shift_end_vai_ate_o_fim() {
    let mut cena = cena();
    cena.files.listing.select_name("a.txt");
    shift(&mut cena, Named::ArrowDown);
    shift(&mut cena, Named::ArrowDown);
    assert_eq!(escolhidos(&cena), ["a.txt", "b.txt", "c.txt"]);
    shift(&mut cena, Named::ArrowUp);
    assert_eq!(escolhidos(&cena), ["a.txt", "b.txt"]);
    shift(&mut cena, Named::End);
    assert_eq!(escolhidos(&cena), ["a.txt", "b.txt", "c.txt", "d.txt"]);
    shift(&mut cena, Named::Home);
    assert_eq!(escolhidos(&cena), ["Fotos", "a.txt"]);
}

#[test]
fn shift_clique_marca_do_cursor_ate_o_item_clicado() {
    let mut cena = cena();
    cena.mandar(Message::Clicked(1));
    cena.mandar(Message::Modifiers(Modifiers::SHIFT));
    cena.mandar(Message::Clicked(3));
    assert_eq!(escolhidos(&cena), ["a.txt", "b.txt", "c.txt"]);
    assert_eq!(cena.selecionado().as_deref(), Some("c.txt"));
    cena.mandar(Message::Modifiers(Modifiers::empty()));
    cena.mandar(Message::Clicked(4));
    cena.mandar(Message::Modifiers(Modifiers::SHIFT));
    cena.mandar(Message::Clicked(2));
    assert_eq!(escolhidos(&cena), ["b.txt", "c.txt", "d.txt"]);
}

#[test]
fn o_intervalo_vale_para_copiar() {
    let mut cena = cena();
    cena.files.listing.select_name("b.txt");
    shift(&mut cena, Named::ArrowDown);
    cena.mandar(Message::Key(Key::Character("c".into()), Modifiers::CTRL));
    let copiados = cena.files.clip.as_ref().map(|clip| clip.paths().len());
    assert_eq!(copiados, Some(2));
}

#[test]
fn espaco_e_setas_sem_shift_continuam_iguais() {
    let mut cena = cena();
    cena.files.listing.select_name("a.txt");
    cena.nomeada(Named::Space);
    assert_eq!(escolhidos(&cena), ["a.txt"]);
    assert_eq!(cena.selecionado().as_deref(), Some("b.txt"));
    cena.nomeada(Named::ArrowDown);
    assert_eq!(escolhidos(&cena), ["a.txt"]);
}

#[test]
fn esc_desfaz_o_intervalo() {
    let mut cena = cena();
    shift(&mut cena, Named::ArrowDown);
    cena.mandar(Message::Escape);
    assert_eq!(cena.files.listing.marked_count(), 0);
}

#[test]
fn lote_da_busca_no_meio_do_intervalo_mantem_o_comeco() {
    use crate::domain::entry::{Kind, entry};
    use crate::domain::search::SearchEvent;
    let mut cena = cena();
    cena.mandar(Message::Key(Key::Character("f".into()), Modifiers::CTRL));
    cena.mandar(Message::Typed("txt".to_owned()));
    cena.mandar(Message::Submit);
    let Some(id) = cena.files.search.as_ref().map(|busca| busca.id) else {
        panic!("a busca deveria ter começado")
    };
    let lote = |nomes: &[&str]| nomes.iter().map(|nome| entry(nome, Kind::File)).collect();
    cena.mandar(Message::Search(
        id,
        SearchEvent::Found(lote(&["a.txt", "b.txt"])),
    ));
    cena.files.listing.select_name("a.txt");
    shift(&mut cena, Named::ArrowDown);
    cena.mandar(Message::Search(id, SearchEvent::Found(lote(&["c.txt"]))));
    shift(&mut cena, Named::ArrowDown);
    assert_eq!(escolhidos(&cena), ["a.txt", "b.txt", "c.txt"]);
}

#[test]
fn sem_selecao_shift_end_marca_do_primeiro_ao_ultimo() {
    let mut cena = cena();
    shift(&mut cena, Named::End);
    assert_eq!(
        escolhidos(&cena),
        ["Fotos", "a.txt", "b.txt", "c.txt", "d.txt"]
    );
    assert_eq!(cena.files.listing.cursor(), Some(4));
}

#[test]
fn sem_selecao_shift_page_down_marca_do_primeiro_ate_o_destino() {
    let mut cena = cena();
    shift(&mut cena, Named::PageDown);
    let Some(destino) = cena.files.listing.cursor() else {
        panic!("Shift+PageDown deveria chegar a um destino");
    };
    assert!(destino > 0);
    assert_eq!(escolhidos(&cena).len(), destino + 1);
}

#[test]
fn sem_selecao_shift_seta_so_seleciona_o_primeiro() {
    let mut cena = cena();
    shift(&mut cena, Named::ArrowDown);
    assert_eq!(cena.files.listing.cursor(), Some(0));
    assert_eq!(escolhidos(&cena), ["Fotos"]);
}
