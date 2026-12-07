use std::fs;
use std::time::{Duration, Instant};

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::state::Mode;
use super::test_scene::Cena;
use crate::domain::context::{Action, Row, Target};
use crate::domain::typing::Typing;

fn letra(cena: &mut Cena, texto: &str) {
    cena.mandar(Message::Key(
        Key::Character(texto.into()),
        Modifiers::empty(),
    ));
}

fn modo(cena: &mut Cena, typing: Typing) {
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::Typing(typing)));
}

fn cena() -> Cena {
    let mut cena = Cena::nova();
    for nome in ["abc", "Apps"] {
        assert!(fs::create_dir(cena.work().join(nome)).is_ok());
    }
    cena.files.refresh();
    cena
}

#[test]
fn por_padrao_as_letras_continuam_sendo_atalhos() {
    let mut cena = cena();
    let marcado = cena
        .files
        .menu_rows(Target::Background)
        .into_iter()
        .any(|row| {
            matches!(
                row,
                Row::Check {
                    action: Action::Typing(Typing::Shortcuts),
                    checked: true,
                    ..
                }
            )
        });
    assert!(marcado);
    cena.files.listing.first();
    letra(&mut cena, "j");
    assert_eq!(cena.files.listing.cursor(), Some(1));
    assert_eq!(cena.files.mode, Mode::Browse);
}

#[test]
fn modo_buscar_abre_a_busca_com_a_letra_digitada() {
    let mut cena = cena();
    modo(&mut cena, Typing::Search);
    letra(&mut cena, "j");
    assert_eq!(cena.files.mode, Mode::Search);
    assert_eq!(cena.files.input, "j");
}

#[test]
fn modo_caminho_abre_o_local_com_a_letra_no_fim() {
    let mut cena = cena();
    modo(&mut cena, Typing::Path);
    letra(&mut cena, "/");
    assert!(matches!(cena.files.mode, Mode::Location(_)));
    assert_eq!(cena.files.input, format!("{}/", cena.work().display()));
}

#[test]
fn modo_prefixo_seleciona_pelo_comeco_do_nome_e_esquece_depois_de_um_segundo() {
    let mut cena = cena();
    modo(&mut cena, Typing::Prefix);
    cena.files.listing.select_name("Fotos");
    letra(&mut cena, "a");
    assert_eq!(cena.selecionado().as_deref(), Some("a.txt"));
    letra(&mut cena, "B");
    assert_eq!(cena.selecionado().as_deref(), Some("abc"));
    cena.files.prefix_at = Instant::now().checked_sub(Duration::from_secs(2));
    letra(&mut cena, "f");
    assert_eq!(cena.selecionado().as_deref(), Some("Fotos"));
}

#[test]
fn nos_modos_ctrl_setas_espaco_e_enter_continuam_iguais() {
    let mut cena = cena();
    modo(&mut cena, Typing::Search);
    cena.mandar(Message::Key(Key::Character("t".into()), Modifiers::CTRL));
    assert_eq!(cena.files.tabs.len(), 2);
    cena.files.listing.first();
    cena.nomeada(Named::Space);
    assert_eq!(cena.files.listing.marked_count(), 1);
    assert_eq!(cena.files.mode, Mode::Browse);
}

#[test]
fn reabrir_mantem_o_modo_de_digitacao() {
    let mut cena = cena();
    modo(&mut cena, Typing::Prefix);
    assert_eq!(cena.reaberta().typing, Typing::Prefix);
}
