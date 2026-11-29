use std::fs;
use std::path::PathBuf;

use iced::keyboard::{Key, Modifiers};

use super::message::{Message, TrashEvent};
use super::test_scene::Cena;
use crate::adapters::home_trash::HomeTrash;
use crate::domain::context::{Action, Target};
use crate::domain::entry::{Kind, entry};
use crate::domain::search::SearchEvent;
use crate::domain::sidebar_location::{SidebarLocation, SidebarTarget};

pub(super) fn buscar(cena: &mut Cena, texto: &str) {
    cena.mandar(Message::Key(Key::Character("f".into()), Modifiers::CTRL));
    cena.mandar(Message::Typed(texto.to_owned()));
    cena.mandar(Message::Submit);
}

pub(super) fn recentes(cena: &Cena, arquivos: &[&str]) -> Vec<PathBuf> {
    let data = cena.dir.path().join("data");
    assert!(fs::create_dir_all(&data).is_ok());
    let caminhos: Vec<PathBuf> = arquivos.iter().map(|nome| cena.work().join(nome)).collect();
    let marcas: String = caminhos
        .iter()
        .map(|caminho| {
            assert!(fs::write(caminho, "x").is_ok());
            let uri = gio::prelude::FileExt::uri(&gio::File::for_path(caminho));
            format!("<bookmark href=\"{uri}\" visited=\"2026-01-01T00:00:00Z\"/>")
        })
        .collect();
    let xbel = format!("<xbel>{marcas}</xbel>");
    assert!(fs::write(data.join("recently-used.xbel"), xbel).is_ok());
    caminhos
}

fn alvos(cena: &Cena) -> Vec<SidebarTarget> {
    cena.files
        .sidebar_items
        .iter()
        .map(|item| item.target.clone())
        .collect()
}

#[test]
fn buscar_em_recentes_filtra_os_recentes_e_esc_traz_todos_de_volta() {
    let mut cena = Cena::nova();
    let caminhos = recentes(&cena, &["praia.jpg", "notas.txt"]);
    cena.mandar(Message::Sidebar(SidebarLocation::Recent));
    buscar(&mut cena, "PRAIA");
    assert_eq!(alvos(&cena), [SidebarTarget::Local(caminhos[0].clone())]);
    assert!(cena.files.search.is_some());
    assert_eq!(cena.files.sidebar_page, Some(SidebarLocation::Recent));
    cena.mandar(Message::Escape);
    assert!(cena.files.search.is_none());
    assert_eq!(alvos(&cena).len(), 2);
}

#[test]
fn buscar_na_lixeira_filtra_os_itens_descartados() {
    let mut cena = Cena::nova();
    let lixeira = HomeTrash::new(cena.dir.path().join("Trash"));
    assert!(fs::write(cena.work().join("praia.jpg"), "x").is_ok());
    assert!(lixeira.put(&cena.work().join("praia.jpg")).is_ok());
    assert!(lixeira.put(&cena.work().join("a.txt")).is_ok());
    cena.mandar(Message::Trash(TrashEvent::Open));
    buscar(&mut cena, "praia");
    let nomes: Vec<_> = cena
        .files
        .listing
        .visible()
        .map(|item| item.name.clone())
        .collect();
    assert_eq!(nomes, ["praia.jpg"]);
    assert!(cena.files.in_trash());
    cena.mandar(Message::Escape);
    assert_eq!(cena.files.listing.len(), 2);
}

#[test]
fn abrir_o_local_do_resultado_vai_para_a_pasta_e_seleciona_o_item() {
    let mut cena = Cena::nova();
    assert!(fs::write(cena.work().join("Fotos/praia.jpg"), "x").is_ok());
    buscar(&mut cena, "praia");
    let Some(id) = cena.files.search.as_ref().map(|busca| busca.id) else {
        panic!("a busca deveria ter começado")
    };
    let achado = entry("Fotos/praia.jpg", Kind::File);
    cena.mandar(Message::Search(id, SearchEvent::Found(vec![achado])));
    let rows = cena.files.menu_rows(Target::File);
    assert!(rows.iter().any(|row| row.offers(Action::OpenItemLocation)));
    cena.mandar(Message::ContextEntry(0));
    cena.mandar(Message::ContextAction(Action::OpenItemLocation));
    assert!(cena.files.search.is_none());
    assert_eq!(cena.files.location, cena.work().join("Fotos"));
    assert_eq!(cena.selecionado().as_deref(), Some("praia.jpg"));
}

#[test]
fn fora_da_busca_o_menu_nao_oferece_abrir_local() {
    let cena = Cena::nova();
    let rows = cena.files.menu_rows(Target::File);
    assert!(
        !rows
            .iter()
            .any(|row| row.action() == Some(Action::OpenItemLocation))
    );
}

#[test]
fn recentes_abrem_o_local_do_item() {
    let mut cena = Cena::nova();
    let caminhos = recentes(&cena, &["praia.jpg"]);
    cena.mandar(Message::Sidebar(SidebarLocation::Recent));
    cena.mandar(Message::RevealSidebarItem(0));
    assert_eq!(cena.files.sidebar_page, None);
    assert_eq!(cena.files.location, cena.work());
    let esperado = caminhos[0]
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned());
    assert_eq!(cena.selecionado(), esperado);
}

#[test]
fn resultado_apagado_antes_de_abrir_avisa_e_sai_da_lista() {
    let mut cena = Cena::nova();
    let alvo = cena.work().join("Fotos/praia.jpg");
    assert!(fs::write(&alvo, "x").is_ok());
    buscar(&mut cena, "praia");
    let Some(id) = cena.files.search.as_ref().map(|busca| busca.id) else {
        panic!("a busca deveria ter começado")
    };
    let achado = entry("Fotos/praia.jpg", Kind::File);
    cena.mandar(Message::Search(id, SearchEvent::Found(vec![achado])));
    assert!(fs::remove_file(&alvo).is_ok());
    cena.mandar(Message::Activated(0));
    assert!(cena.abertos().is_empty());
    assert!(cena.files.notice.is_some());
    assert!(cena.files.listing.is_empty());
}

#[test]
fn trocar_a_consulta_durante_a_busca_descarta_os_achados_da_anterior() {
    let mut cena = Cena::nova();
    buscar(&mut cena, "praia");
    let Some(antiga) = cena.files.search.as_ref().map(|busca| busca.id) else {
        panic!("a busca deveria ter começado")
    };
    buscar(&mut cena, "notas");
    let achado = entry("Fotos/praia.jpg", Kind::File);
    cena.mandar(Message::Search(antiga, SearchEvent::Found(vec![achado])));
    assert!(cena.files.listing.is_empty());
    assert_eq!(
        cena.files.search.as_ref().map(|busca| busca.query.as_str()),
        Some("notas")
    );
}

#[test]
fn favoritos_continuam_sem_busca() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Sidebar(SidebarLocation::Favorites));
    cena.mandar(Message::Key(Key::Character("f".into()), Modifiers::CTRL));
    assert!(cena.files.search.is_none());
    assert_ne!(cena.files.mode, super::state::Mode::Search);
}
