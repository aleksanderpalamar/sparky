use std::fs;

use super::message::{Message, TrashEvent};
use super::search_scope_tests::{buscar, recentes};
use super::test_scene::Cena;
use crate::adapters::home_trash::HomeTrash;
use crate::domain::sidebar_location::SidebarLocation;

#[test]
fn abrir_pasta_remota_durante_a_busca_encerra_a_busca() {
    let mut cena = Cena::nova();
    buscar(&mut cena, "praia");
    assert!(cena.files.search.is_some());
    let remota = gio::prelude::FileExt::uri(&gio::File::for_path(cena.work().join("Fotos")));
    let tarefa = cena.files.load_network(remota.to_string());
    super::test_tasks::concluir(&mut cena.files, tarefa, 10);
    assert!(cena.files.search.is_none());
    assert_eq!(cena.files.network_uri.as_deref(), Some(remota.as_str()));
    cena.mandar(Message::Escape);
    assert_eq!(cena.files.network_uri.as_deref(), Some(remota.as_str()));
}

#[test]
fn falha_ao_ler_os_recentes_avisa_e_nao_conclui_a_busca() {
    let mut cena = Cena::nova();
    recentes(&cena, &["praia.jpg"]);
    cena.mandar(Message::Sidebar(SidebarLocation::Recent));
    let xbel = cena.dir.path().join("data/recently-used.xbel");
    assert!(fs::remove_file(&xbel).is_ok() && fs::create_dir(&xbel).is_ok());
    buscar(&mut cena, "praia");
    assert!(cena.files.search.is_none());
    assert!(matches!(
        cena.files.notice,
        Some(sparky_ui::notice::Notice::Error(_))
    ));
}

#[test]
fn falha_ao_ler_a_lixeira_avisa_e_nao_conclui_a_busca() {
    let mut cena = Cena::nova();
    let lixeira = HomeTrash::new(cena.dir.path().join("Trash"));
    assert!(lixeira.put(&cena.work().join("a.txt")).is_ok());
    cena.mandar(Message::Trash(TrashEvent::Open));
    assert!(fs::remove_dir_all(cena.dir.path().join("Trash/files")).is_ok());
    buscar(&mut cena, "a");
    assert!(cena.files.search.is_none());
    assert!(matches!(
        cena.files.notice,
        Some(sparky_ui::notice::Notice::Error(_))
    ));
}
