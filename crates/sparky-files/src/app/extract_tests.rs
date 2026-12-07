use std::fs;

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::context::{Action, Target};

fn com_zip() -> Cena {
    let cena = Cena::nova();
    assert!(fs::write(cena.work().join("fotos.zip"), "zip").is_ok());
    let mut cena = cena;
    cena.mandar(Message::FolderChanged);
    cena.files.listing.select_name("fotos.zip");
    cena
}

fn aviso(cena: &Cena) -> String {
    cena.files
        .notice
        .as_ref()
        .map(|notice| notice.text().to_owned())
        .unwrap_or_default()
}

#[test]
fn e_extrai_aqui_seleciona_o_resultado_e_ctrl_z_desfaz() {
    let mut cena = com_zip();
    cena.tecla_concluida("e");
    assert!(cena.work().join("fotos/conteudo.txt").is_file());
    assert!(cena.files.jobs.is_empty());
    assert_eq!(cena.selecionado().as_deref(), Some("fotos"));
    assert_eq!(aviso(&cena), "Extraído em fotos");
    assert_eq!(cena.files.journal.len(), 1);
}

#[test]
fn desfazer_a_extracao_manda_a_pasta_para_a_lixeira() {
    let mut cena = com_zip();
    cena.tecla_concluida("e");
    cena.mandar(Message::Key(
        iced::keyboard::Key::Character("z".into()),
        iced::keyboard::Modifiers::CTRL,
    ));
    assert!(!cena.work().join("fotos").exists());
    assert!(cena.dir.path().join("Trash/files/fotos").exists());
}

#[test]
fn e_sobre_arquivo_que_nao_e_compactado_nao_faz_nada() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    cena.tecla_concluida("e");
    assert!(cena.files.jobs.is_empty());
    assert!(!cena.work().join("a").exists());
}

#[test]
fn menu_de_um_compactado_oferece_extrair_aqui() {
    let mut cena = com_zip();
    let indice = cena.files.listing.cursor().expect("item selecionado");
    cena.mandar(Message::ContextEntry(indice));
    assert_eq!(
        cena.files.context.as_ref().map(|menu| menu.target),
        Some(Target::Archive)
    );
    cena.concluir(Message::ContextAction(Action::Extract));
    assert!(cena.work().join("fotos/conteudo.txt").is_file());
}

fn com_trancado() -> Cena {
    let cena = Cena::nova();
    assert!(fs::write(cena.work().join("trancado.zip"), "zip").is_ok());
    let mut cena = cena;
    cena.mandar(Message::FolderChanged);
    cena.files.listing.select_name("trancado.zip");
    cena
}

#[test]
fn extrair_em_leva_o_conteudo_para_a_pasta_escolhida() {
    let mut cena = com_zip();
    let rows = cena.files.menu_rows(Target::Archive);
    assert!(rows.iter().any(|row| row.offers(Action::ExtractTo)));
    cena.mandar(Message::ContextEntry(
        cena.files.listing.cursor().expect("item selecionado"),
    ));
    cena.mandar(Message::ContextAction(Action::ExtractTo));
    cena.mandar(Message::Typed("Fotos".to_owned()));
    cena.concluir(Message::Submit);
    assert!(cena.work().join("Fotos/fotos/conteudo.txt").is_file());
    assert!(!cena.work().join("fotos").exists());
}

#[test]
fn extrair_em_um_arquivo_avisa_e_nao_extrai() {
    let mut cena = com_zip();
    cena.mandar(Message::ContextEntry(
        cena.files.listing.cursor().expect("item selecionado"),
    ));
    cena.mandar(Message::ContextAction(Action::ExtractTo));
    cena.mandar(Message::Typed("a.txt".to_owned()));
    cena.concluir(Message::Submit);
    assert!(cena.files.jobs.is_empty());
    assert!(!aviso(&cena).is_empty());
}

#[test]
fn arquivo_com_senha_pede_a_senha_e_a_errada_pergunta_de_novo() {
    let mut cena = com_trancado();
    cena.tecla_concluida("e");
    assert!(matches!(cena.files.mode, super::state::Mode::Passphrase(_)));
    assert!(aviso(&cena).contains("pede senha"));
    cena.mandar(Message::Typed("errada".to_owned()));
    cena.concluir(Message::Submit);
    assert!(matches!(cena.files.mode, super::state::Mode::Passphrase(_)));
    assert!(aviso(&cena).contains("incorreta"));
    cena.mandar(Message::Typed("segredo".to_owned()));
    cena.concluir(Message::Submit);
    assert!(cena.work().join("trancado/conteudo.txt").is_file());
}

#[test]
fn esc_na_senha_cancela_sem_extrair() {
    let mut cena = com_trancado();
    cena.tecla_concluida("e");
    cena.mandar(Message::Escape);
    assert_eq!(cena.files.mode, super::state::Mode::Browse);
    assert!(!cena.work().join("trancado").exists());
}
