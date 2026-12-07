use std::fs;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::{GalleryEvent, Message};
use super::test_scene::Cena;
use crate::domain::context::{Action, Target};
use crate::domain::thumbnail::Thumbnail;

fn imagem() -> Thumbnail {
    Thumbnail {
        width: 2,
        height: 1,
        rgba: vec![0; 8],
    }
}

fn cena() -> Cena {
    let mut cena = Cena::nova();
    for nome in ["a.png", "b.txt", "c.jpg"] {
        assert!(fs::write(cena.work().join(nome), "x").is_ok());
    }
    cena.files.refresh();
    cena
}

fn abrir(cena: &mut Cena, nome: &str) {
    cena.files.listing.select_name(nome);
    cena.mandar(Message::ContextEntry(
        cena.files.listing.cursor().expect("item selecionado"),
    ));
    cena.mandar(Message::ContextAction(Action::Gallery));
}

fn pedido(cena: &Cena) -> u64 {
    cena.files
        .gallery
        .as_ref()
        .map_or(0, |gallery| gallery.request)
}

fn aberta(cena: &Cena) -> Option<String> {
    cena.files
        .gallery
        .as_ref()
        .and_then(|gallery| gallery.path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
}

#[test]
fn menu_de_imagem_abre_a_galeria_e_de_texto_nao_oferece() {
    let mut cena = cena();
    cena.files.listing.select_name("b.txt");
    let rows = cena.files.menu_rows(Target::File);
    assert!(!rows.iter().any(|row| row.offers(Action::Gallery)));
    abrir(&mut cena, "a.png");
    assert_eq!(aberta(&cena).as_deref(), Some("a.png"));
    assert!(
        cena.files
            .gallery
            .as_ref()
            .is_some_and(|gallery| gallery.image.is_none())
    );
}

#[test]
fn a_imagem_chega_pelo_pedido_atual_e_respostas_antigas_sao_descartadas() {
    let mut cena = cena();
    abrir(&mut cena, "a.png");
    let antigo = pedido(&cena);
    cena.mandar(Message::Key(
        Key::Named(Named::ArrowRight),
        Modifiers::empty(),
    ));
    assert_eq!(aberta(&cena).as_deref(), Some("c.jpg"));
    cena.mandar(Message::Gallery(GalleryEvent::Ready(
        antigo,
        Some(imagem()),
    )));
    assert!(
        cena.files
            .gallery
            .as_ref()
            .is_some_and(|gallery| gallery.image.is_none())
    );
    let atual = pedido(&cena);
    cena.mandar(Message::Gallery(GalleryEvent::Ready(atual, Some(imagem()))));
    assert!(
        cena.files
            .gallery
            .as_ref()
            .is_some_and(|gallery| gallery.image.is_some())
    );
}

#[test]
fn setas_pulam_o_que_nao_e_imagem_e_param_nas_pontas() {
    let mut cena = cena();
    abrir(&mut cena, "c.jpg");
    cena.mandar(Message::Key(
        Key::Named(Named::ArrowRight),
        Modifiers::empty(),
    ));
    assert_eq!(aberta(&cena).as_deref(), Some("c.jpg"));
    cena.mandar(Message::Gallery(GalleryEvent::Previous));
    assert_eq!(aberta(&cena).as_deref(), Some("a.png"));
    assert_eq!(cena.selecionado().as_deref(), Some("a.png"));
}

#[test]
fn esc_fecha_e_a_resposta_que_chega_depois_e_ignorada() {
    let mut cena = cena();
    abrir(&mut cena, "a.png");
    let atual = pedido(&cena);
    cena.mandar(Message::Escape);
    assert!(cena.files.gallery.is_none());
    cena.mandar(Message::Gallery(GalleryEvent::Ready(atual, Some(imagem()))));
    assert!(cena.files.gallery.is_none());
}

#[test]
fn trocar_de_aba_fecha_a_galeria() {
    let mut cena = cena();
    cena.mandar(Message::Key(Key::Character("t".into()), Modifiers::CTRL));
    abrir(&mut cena, "a.png");
    let atual = pedido(&cena);
    cena.mandar(Message::Tab(0));
    assert!(cena.files.gallery.is_none());
    cena.mandar(Message::Gallery(GalleryEvent::Ready(atual, Some(imagem()))));
    assert!(cena.files.gallery.is_none());
}

#[test]
fn imagem_que_nao_abre_mostra_falha_sem_travar() {
    let mut cena = cena();
    abrir(&mut cena, "a.png");
    cena.concluir(Message::Gallery(GalleryEvent::Next));
    let falhou = cena
        .files
        .gallery
        .as_ref()
        .is_some_and(|gallery| gallery.failed);
    assert!(falhou);
    assert_eq!(aberta(&cena).as_deref(), Some("c.jpg"));
}
