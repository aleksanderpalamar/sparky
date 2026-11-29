use std::fs;

use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::adapters::preference_file::{PreferenceFile, Section};
use crate::domain::context::{Action, Row, Target};
use crate::domain::order::Folders;
use crate::domain::preferences::{Click, Preference};
use crate::ports::PreferenceStore;

fn nomes(cena: &Cena) -> Vec<String> {
    cena.files
        .listing
        .visible()
        .map(|item| item.name.clone())
        .collect()
}

fn marcado(cena: &Cena, preference: Preference) -> Option<bool> {
    cena.files
        .menu_rows(Target::Background)
        .into_iter()
        .find_map(|row| match row {
            Row::Check {
                action, checked, ..
            } if action == Action::Toggle(preference) => Some(checked),
            _ => None,
        })
}

fn alternar(cena: &mut Cena, preference: Preference) {
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::Toggle(preference)));
}

fn configuracao(cena: &Cena) -> std::path::PathBuf {
    cena.dir.path().join("config/sparky/files.toml")
}

#[test]
fn pastas_primeiro_vem_marcado_e_desmarcar_mistura_pastas_e_arquivos() {
    let mut cena = Cena::nova();
    assert_eq!(nomes(&cena), ["Fotos", "a.txt"]);
    assert_eq!(marcado(&cena, Preference::FoldersFirst), Some(true));
    alternar(&mut cena, Preference::FoldersFirst);
    assert_eq!(nomes(&cena), ["a.txt", "Fotos"]);
    assert_eq!(marcado(&cena, Preference::FoldersFirst), Some(false));
}

#[test]
fn reabrir_o_aplicativo_mantem_pastas_clique_e_zoom() {
    let mut cena = Cena::nova();
    alternar(&mut cena, Preference::FoldersFirst);
    alternar(&mut cena, Preference::SingleClick);
    cena.mandar(Message::Key(Key::Character("=".into()), Modifiers::CTRL));
    let reaberta = cena.reaberta();
    assert_eq!(reaberta.folders, Folders::Mixed);
    assert_eq!(reaberta.click, Click::Single);
    assert_eq!(reaberta.zooms.grid, 125);
    let nomes: Vec<_> = reaberta
        .listing
        .visible()
        .map(|item| item.name.clone())
        .collect();
    assert_eq!(nomes, ["a.txt", "Fotos"]);
}

#[test]
fn a_opcao_de_pastas_vale_para_as_outras_abas() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Key(Key::Character("t".into()), Modifiers::CTRL));
    alternar(&mut cena, Preference::FoldersFirst);
    cena.mandar(Message::Tab(0));
    assert_eq!(nomes(&cena), ["a.txt", "Fotos"]);
}

#[test]
fn com_um_clique_soltar_o_botao_abre_a_pasta() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Clicked(0));
    cena.mandar(Message::Released);
    assert_eq!(cena.files.location, cena.work());
    alternar(&mut cena, Preference::SingleClick);
    cena.mandar(Message::Clicked(0));
    cena.concluir(Message::Released);
    assert_eq!(cena.files.location, cena.work().join("Fotos"));
}

#[test]
fn config_invalido_avisa_e_usa_o_padrao() {
    let cena = Cena::nova();
    let arquivo = configuracao(&cena);
    assert!(fs::create_dir_all(arquivo.parent().unwrap_or(cena.dir.path())).is_ok());
    assert!(fs::write(&arquivo, "[files\n").is_ok());
    let reaberta = cena.reaberta();
    assert!(reaberta.notice.is_some());
    assert_eq!(reaberta.folders, Folders::First);
}

#[test]
fn seletor_usa_a_propria_secao() {
    let mut cena = Cena::nova();
    let arquivo = configuracao(&cena);
    let seletor = PreferenceFile::new(arquivo.clone(), Section::Chooser);
    cena.files.adopt_store(Box::new(seletor));
    cena.mandar(Message::Key(Key::Character("=".into()), Modifiers::CTRL));
    let gerenciador = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert_eq!(gerenciador.load().map(|p| p.zooms.grid), Ok(100));
    let seletor = PreferenceFile::new(arquivo, Section::Chooser);
    assert_eq!(seletor.load().map(|p| p.zooms.grid), Ok(125));
}

#[test]
fn com_um_clique_tambem_abre_durante_o_filtro() {
    let mut cena = Cena::nova();
    alternar(&mut cena, Preference::SingleClick);
    cena.tecla("/");
    cena.mandar(Message::Typed("fot".to_owned()));
    assert_eq!(cena.files.mode, super::state::Mode::Filter);
    cena.mandar(Message::Clicked(0));
    cena.concluir(Message::Released);
    assert_eq!(cena.files.location, cena.work().join("Fotos"));
}

#[test]
fn no_filtro_o_clique_nao_comeca_arraste() {
    let mut cena = Cena::nova();
    cena.tecla("/");
    cena.mandar(Message::Clicked(0));
    cena.mandar(Message::Pointer(iced::Point::new(400.0, 400.0)));
    assert!(!matches!(
        cena.files.gesture,
        super::drop::Gesture::Dragging { .. }
    ));
}

#[test]
fn zoom_em_outra_janela_nao_desfaz_o_clique_simples() {
    let mut cena = Cena::nova();
    let mut outra = cena.reaberta();
    alternar(&mut cena, Preference::SingleClick);
    outra.zoom(crate::domain::zoom::ZoomStep::In);
    assert_eq!(outra.click, Click::Single);
    let terceira = cena.reaberta();
    assert_eq!((terceira.click, terceira.zooms.grid), (Click::Single, 125));
}
