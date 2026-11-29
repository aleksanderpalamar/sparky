use std::fs;

use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::adapters::sort_file::SortFile;
use crate::domain::order::{Folders, SortDirection, SortKey};

fn pastas(cena: &Cena) {
    for pasta in ["A", "B"] {
        assert!(fs::create_dir_all(cena.work().join(pasta)).is_ok());
    }
}

fn ordem(cena: &Cena) -> (SortKey, SortDirection) {
    let order = cena.files.listing.order();
    (order.key, order.direction)
}

#[test]
fn cada_pasta_volta_com_a_propria_ordem() {
    let mut cena = Cena::nova();
    pastas(&cena);
    cena.files.go(cena.work().join("A"));
    cena.mandar(Message::Sort(SortKey::Size));
    cena.files.go(cena.work().join("B"));
    assert_eq!(ordem(&cena), (SortKey::Name, SortDirection::Ascending));
    cena.mandar(Message::Sort(SortKey::Modified));
    cena.files.go(cena.work().join("A"));
    assert_eq!(ordem(&cena), (SortKey::Size, SortDirection::Ascending));
    cena.files.go(cena.work().join("B"));
    assert_eq!(ordem(&cena), (SortKey::Modified, SortDirection::Ascending));
}

#[test]
fn reabrir_o_aplicativo_lembra_a_ordem_da_pasta_inicial() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Key(Key::Character("S".into()), Modifiers::empty()));
    let reaberta = cena.reaberta();
    let order = reaberta.listing.order();
    assert_eq!(
        (order.key, order.direction),
        (SortKey::Name, SortDirection::Descending)
    );
}

#[test]
fn voltar_para_nome_crescente_esquece_a_pasta() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Sort(SortKey::Size));
    cena.mandar(Message::Sort(SortKey::Name));
    assert_eq!(cena.files.sorts.recall(&cena.work()), None);
}

#[test]
fn a_ordem_lembrada_respeita_pastas_primeiro() {
    let mut cena = Cena::nova();
    cena.files.folders = Folders::Mixed;
    cena.mandar(Message::Sort(SortKey::Type));
    cena.files.go(cena.work().join("Fotos"));
    cena.files.go(cena.work());
    assert_eq!(cena.files.listing.order().folders, Folders::Mixed);
    assert_eq!(cena.files.listing.order().key, SortKey::Type);
}

#[test]
fn ordenar_resultados_da_busca_nao_muda_a_ordem_da_pasta() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Key(Key::Character("f".into()), Modifiers::CTRL));
    cena.mandar(Message::Typed("a".to_owned()));
    cena.mandar(Message::Submit);
    cena.mandar(Message::Sort(SortKey::Size));
    assert_eq!(cena.files.sorts.recall(&cena.work()), None);
}

#[test]
fn seletor_lembra_em_arquivo_proprio() {
    let mut cena = Cena::nova();
    let arquivo = cena.dir.path().join("state/sparky/files-sort-chooser");
    cena.files
        .adopt_sorts(Box::new(SortFile::new(arquivo.clone())));
    cena.mandar(Message::Sort(SortKey::Size));
    let gerenciador = cena.dir.path().join("state/sparky/files-sort");
    assert!(!gerenciador.exists());
    assert!(fs::read_to_string(arquivo).is_ok_and(|texto| texto.contains("size")));
}

#[test]
fn outra_janela_ordenando_outra_pasta_nao_apaga_esta() {
    let mut cena = Cena::nova();
    pastas(&cena);
    let mut outra = cena.reaberta();
    cena.files.go(cena.work().join("A"));
    cena.mandar(Message::Sort(SortKey::Size));
    outra.go(cena.work().join("B"));
    outra.arrange(outra.listing.order().choose(SortKey::Type));
    let terceira = cena.reaberta();
    assert_eq!(
        terceira.sorts.recall(&cena.work().join("A")),
        Some((SortKey::Size, SortDirection::Ascending))
    );
    assert_eq!(
        terceira.sorts.recall(&cena.work().join("B")),
        Some((SortKey::Type, SortDirection::Ascending))
    );
}
