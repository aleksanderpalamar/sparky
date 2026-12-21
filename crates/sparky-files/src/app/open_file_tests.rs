use std::fs;

use iced::keyboard::key::Named;

use super::message::{Message, OpenFileEvent};
use super::mode::Mode;
use super::test_scene::Cena;
use crate::domain::application::Remember;
use crate::domain::open_habit::Habit;
use crate::ports::chooser::Shown;

fn perguntar(cena: &mut Cena) {
    cena.files.listing.select_name("a.txt");
    cena.nomeada(Named::Enter);
}

fn evento(cena: &mut Cena, evento: OpenFileEvent) {
    cena.concluir(Message::OpenFile(evento));
}

#[test]
fn abrir_um_arquivo_pergunta_antes_com_o_app_padrao_escolhido() {
    let mut cena = Cena::nova();
    perguntar(&mut cena);
    let Some(janela) = cena.files.open_file.as_ref() else {
        panic!("deveria perguntar")
    };
    assert_eq!(janela.path, cena.work().join("a.txt"));
    assert_eq!(janela.size, Some(2));
    assert_eq!(janela.action, Habit::Open);
    assert_eq!(janela.selected.as_deref(), Some("teste.desktop"));
    assert_eq!(janela.remember, Remember::Once);
    assert!(cena.abertos().is_empty());
}

#[test]
fn ok_abre_no_app_escolhido_e_continua_perguntando_depois() {
    let mut cena = Cena::nova();
    perguntar(&mut cena);
    evento(
        &mut cena,
        OpenFileEvent::Application("outro.desktop".to_owned()),
    );
    cena.nomeada(Named::Enter);
    assert!(cena.files.open_file.is_none());
    assert_eq!(
        cena.escolhas(),
        [("outro.desktop".to_owned(), Remember::Once)]
    );
    perguntar(&mut cena);
    assert!(cena.files.open_file.is_some());
}

#[test]
fn fazer_sempre_abre_direto_da_proxima_vez() {
    let mut cena = Cena::nova();
    perguntar(&mut cena);
    evento(&mut cena, OpenFileEvent::Remember(true));
    evento(&mut cena, OpenFileEvent::Confirm);
    assert_eq!(
        cena.escolhas(),
        [("teste.desktop".to_owned(), Remember::Always)]
    );
    perguntar(&mut cena);
    assert!(cena.files.open_file.is_none());
    assert_eq!(cena.abertos().len(), 2);
}

#[test]
fn salvar_guarda_uma_copia_na_pasta_escolhida() {
    let mut cena = Cena::nova();
    cena.janela.escolher(cena.work().join("Fotos"));
    perguntar(&mut cena);
    evento(&mut cena, OpenFileEvent::Action(Habit::Save));
    evento(&mut cena, OpenFileEvent::Confirm);
    let copia = fs::read_to_string(cena.work().join("Fotos/a.txt")).ok();
    assert_eq!(copia.as_deref(), Some("oi"));
    assert!(cena.work().join("a.txt").exists());
    assert!(cena.abertos().is_empty());
    assert_eq!(cena.janela.pedidos().len(), 1);
}

#[test]
fn desistir_da_pasta_nao_copia_nem_abre() {
    let mut cena = Cena::nova();
    cena.janela.responder(Shown::Cancelled);
    perguntar(&mut cena);
    evento(&mut cena, OpenFileEvent::Action(Habit::Save));
    evento(&mut cena, OpenFileEvent::Confirm);
    assert!(cena.files.open_file.is_none());
    assert!(!cena.work().join("Fotos/a.txt").exists());
    assert!(cena.abertos().is_empty());
}

#[test]
fn esc_cancela_e_as_setas_trocam_a_acao() {
    let mut cena = Cena::nova();
    perguntar(&mut cena);
    cena.nomeada(Named::ArrowDown);
    let acao = |cena: &Cena| cena.files.open_file.as_ref().map(|janela| janela.action);
    assert_eq!(acao(&cena), Some(Habit::Save));
    cena.nomeada(Named::ArrowUp);
    assert_eq!(acao(&cena), Some(Habit::Open));
    cena.mandar(Message::Escape);
    assert!(cena.files.open_file.is_none());
    assert!(cena.abertos().is_empty());
}

#[test]
fn sem_app_padrao_ok_espera_uma_escolha() {
    let mut cena = Cena::nova();
    cena.sem_aplicativo();
    perguntar(&mut cena);
    evento(&mut cena, OpenFileEvent::Confirm);
    assert!(cena.files.open_file.is_some());
    evento(
        &mut cena,
        OpenFileEvent::Application("inexistente.desktop".to_owned()),
    );
    evento(&mut cena, OpenFileEvent::Confirm);
    assert!(cena.files.open_file.is_some());
    evento(
        &mut cena,
        OpenFileEvent::Application("outro.desktop".to_owned()),
    );
    evento(&mut cena, OpenFileEvent::Confirm);
    assert_eq!(cena.abertos(), [cena.work().join("a.txt")]);
}

#[test]
fn escolher_um_app_volta_de_salvar_para_abrir() {
    let mut cena = Cena::nova();
    perguntar(&mut cena);
    evento(&mut cena, OpenFileEvent::Action(Habit::Save));
    evento(
        &mut cena,
        OpenFileEvent::Application("outro.desktop".to_owned()),
    );
    let acao = cena.files.open_file.as_ref().map(|janela| janela.action);
    assert_eq!(acao, Some(Habit::Open));
}

fn com_appimage() -> Cena {
    let mut cena = Cena::nova();
    assert!(fs::write(cena.work().join("Tool.AppImage"), "elf").is_ok());
    cena.files.refresh();
    cena.files.listing.select_name("Tool.AppImage");
    cena.nomeada(Named::Enter);
    cena
}

#[test]
fn abrir_um_appimage_pergunta_se_deve_executar() {
    let cena = com_appimage();
    assert_eq!(
        cena.files.mode,
        Mode::ConfirmRunAppImage(cena.work().join("Tool.AppImage"))
    );
    assert!(cena.files.open_file.is_none());
    assert!(cena.executados().is_empty());
}

#[test]
fn confirmar_executa_o_appimage() {
    let mut cena = com_appimage();
    cena.concluir(Message::DialogConfirm);
    assert_eq!(cena.executados(), vec![cena.work().join("Tool.AppImage")]);
    assert_eq!(cena.files.mode, Mode::Browse);
}

#[test]
fn cancelar_nao_executa_nada() {
    let mut cena = com_appimage();
    cena.concluir(Message::DialogCancel);
    assert!(cena.executados().is_empty());
    assert_eq!(cena.files.mode, Mode::Browse);
}
