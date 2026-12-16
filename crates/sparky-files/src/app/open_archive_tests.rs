use std::fs;

use super::message::{Message, OpenFileEvent};
use super::test_scene::Cena;
use crate::domain::choice::Purpose;
use crate::ports::chooser::Shown;

fn com_zip() -> Cena {
    let cena = Cena::nova();
    assert!(fs::write(cena.work().join("fotos.zip"), "zip").is_ok());
    let mut cena = cena;
    cena.mandar(Message::FolderChanged);
    cena.files.listing.select_name("fotos.zip");
    cena
}

fn abrir_selecionado(cena: &mut Cena) {
    let indice = cena.files.listing.cursor().expect("item selecionado");
    cena.concluir(Message::Activated(indice));
}

#[test]
fn abrir_um_compactado_pergunta_o_destino_sem_chamar_o_programa_padrao() {
    let mut cena = com_zip();
    abrir_selecionado(&mut cena);
    assert!(cena.abertos().is_empty());
    let pedidos = cena.janela.pedidos();
    assert_eq!(pedidos.len(), 1);
    assert_eq!(
        pedidos[0].purpose,
        Purpose::Open {
            multiple: false,
            directory: true
        }
    );
    assert_eq!(pedidos[0].folder.as_deref(), Some(cena.work().as_path()));
}

#[test]
fn escolher_a_pasta_extrai_o_compactado_nela() {
    let mut cena = com_zip();
    cena.janela.escolher(cena.work().join("Fotos"));
    abrir_selecionado(&mut cena);
    assert!(cena.work().join("Fotos/fotos/conteudo.txt").is_file());
    assert!(!cena.work().join("fotos").exists());
}

#[test]
fn enter_num_compactado_tambem_pergunta_o_destino() {
    let mut cena = com_zip();
    cena.janela.escolher(cena.work().join("Fotos"));
    cena.concluir(Message::Key(
        iced::keyboard::Key::Named(iced::keyboard::key::Named::Enter),
        iced::keyboard::Modifiers::empty(),
    ));
    assert!(cena.abertos().is_empty());
    assert!(cena.work().join("Fotos/fotos/conteudo.txt").is_file());
}

#[test]
fn cancelar_a_janela_nao_extrai_nada() {
    let mut cena = com_zip();
    cena.janela.responder(Shown::Cancelled);
    abrir_selecionado(&mut cena);
    assert!(cena.files.jobs.is_empty());
    assert!(!cena.work().join("fotos").exists());
    assert!(cena.files.notice.is_none());
}

#[test]
fn falha_da_janela_avisa_e_nao_extrai() {
    let mut cena = com_zip();
    cena.janela.responder(Shown::Failed);
    abrir_selecionado(&mut cena);
    assert!(cena.abertos().is_empty());
    assert!(cena.files.jobs.is_empty());
    let aviso = cena
        .files
        .notice
        .as_ref()
        .map(|notice| notice.text().to_owned());
    assert_eq!(
        aviso.as_deref(),
        Some("Não foi possível abrir a janela de destino")
    );
}

#[test]
fn arquivo_comum_continua_no_programa_padrao() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    abrir_selecionado(&mut cena);
    assert!(cena.files.open_file.is_some());
    cena.mandar(Message::OpenFile(OpenFileEvent::Confirm));
    assert_eq!(cena.abertos(), [cena.work().join("a.txt")]);
    assert!(cena.janela.pedidos().is_empty());
}
