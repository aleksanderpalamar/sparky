use std::fs;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::context::{Action, Target};
use crate::view::tabs::titles;

fn enter(cena: &mut Cena, modifiers: Modifiers) {
    cena.mandar(Message::Key(Key::Named(Named::Enter), modifiers));
}

#[test]
fn ctrl_enter_abre_a_pasta_em_nova_aba_sem_sair_da_atual() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("Fotos");
    enter(&mut cena, Modifiers::CTRL);
    assert_eq!(cena.files.tabs.len(), 2);
    assert_eq!(cena.files.tabs.active(), 0);
    assert_eq!(cena.files.location, cena.work());
    assert_eq!(titles(&cena.files), ["work", "Fotos"]);
    assert!(fs::write(cena.work().join("Fotos/nova.txt"), "x").is_ok());
    cena.mandar(Message::Tab(1));
    assert_eq!(cena.files.location, cena.work().join("Fotos"));
    assert!(cena.files.listing.find("nova.txt").is_some());
    assert_eq!(cena.selecionado(), None);
    assert_eq!(cena.files.history.previous(), None);
}

#[test]
fn ctrl_enter_abre_uma_aba_por_pasta_marcada_e_ignora_arquivos() {
    let mut cena = Cena::nova();
    assert!(fs::create_dir(cena.work().join("Musica")).is_ok());
    cena.files.refresh();
    for nome in ["Fotos", "Musica", "a.txt"] {
        cena.files.listing.select_name(nome);
        cena.files.listing.toggle_mark();
    }
    enter(&mut cena, Modifiers::CTRL);
    assert_eq!(titles(&cena.files), ["work", "Fotos", "Musica"]);
    assert_eq!(cena.files.tabs.active(), 0);
}

#[test]
fn ctrl_enter_em_arquivo_nao_abre_aba() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    enter(&mut cena, Modifiers::CTRL);
    assert_eq!(cena.files.tabs.len(), 1);
    assert!(cena.abertos().is_empty());
}

#[test]
fn shift_enter_abre_a_pasta_em_outra_janela() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("Fotos");
    enter(&mut cena, Modifiers::SHIFT);
    assert_eq!(cena.janelas(), [cena.work().join("Fotos")]);
    assert_eq!(cena.files.tabs.len(), 1);
    assert_eq!(cena.files.location, cena.work());
}

#[test]
fn menu_da_pasta_abre_em_nova_aba_e_em_nova_janela() {
    let mut cena = Cena::nova();
    let indice = (0..cena.files.listing.len())
        .find(|indice| {
            cena.files
                .listing
                .get(*indice)
                .is_some_and(|item| item.name == "Fotos")
        })
        .unwrap_or_default();
    let rows = cena.files.menu_rows(Target::Folder);
    assert!(rows.iter().any(|row| row.offers(Action::OpenInNewTab)));
    assert!(rows.iter().any(|row| row.offers(Action::OpenInNewWindow)));
    cena.mandar(Message::ContextEntry(indice));
    cena.mandar(Message::ContextAction(Action::OpenInNewTab));
    assert_eq!(cena.files.tabs.len(), 2);
    cena.mandar(Message::ContextEntry(indice));
    cena.mandar(Message::ContextAction(Action::OpenInNewWindow));
    assert_eq!(cena.janelas(), [cena.work().join("Fotos")]);
}

#[test]
fn menu_de_arquivo_nao_oferece_nova_aba() {
    let cena = Cena::nova();
    let rows = cena.files.menu_rows(Target::File);
    assert!(
        !rows
            .iter()
            .any(|row| row.action() == Some(Action::OpenInNewTab))
    );
    assert!(
        !rows
            .iter()
            .any(|row| row.action() == Some(Action::OpenInNewWindow))
    );
}

#[test]
fn lixeira_nao_abre_pasta_descartada_em_nova_aba() {
    let mut cena = Cena::nova();
    let trash = crate::adapters::home_trash::HomeTrash::new(cena.dir.path().join("Trash"));
    assert!(trash.put(&cena.work().join("Fotos")).is_ok());
    cena.mandar(Message::Trash(super::message::TrashEvent::Open));
    cena.files.listing.select_name("Fotos");
    enter(&mut cena, Modifiers::CTRL);
    enter(&mut cena, Modifiers::SHIFT);
    assert_eq!(cena.files.tabs.len(), 1);
    assert!(cena.janelas().is_empty());
}

#[test]
fn abrir_no_terminal_pela_pasta_e_pela_area_vazia() {
    let mut cena = Cena::nova();
    let indice = (0..cena.files.listing.len())
        .find(|indice| {
            cena.files
                .listing
                .get(*indice)
                .is_some_and(|item| item.name == "Fotos")
        })
        .unwrap_or_default();
    assert!(
        cena.files
            .menu_rows(Target::Folder)
            .iter()
            .any(|row| row.offers(Action::OpenTerminal))
    );
    assert!(
        !cena
            .files
            .menu_rows(Target::File)
            .iter()
            .any(|row| row.action() == Some(Action::OpenTerminal))
    );
    cena.mandar(Message::ContextEntry(indice));
    cena.mandar(Message::ContextAction(Action::OpenTerminal));
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::OpenTerminal));
    assert_eq!(cena.terminais(), [cena.work().join("Fotos"), cena.work()]);
}
