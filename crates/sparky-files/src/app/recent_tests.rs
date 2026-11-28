use std::fs;
use std::path::PathBuf;

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::context::{Action, Row, Target};
use crate::domain::preferences::{Preference, Recents};
use crate::domain::sidebar_location::SidebarLocation;

fn com_recentes(cena: &Cena, nomes: &[&str]) -> Vec<PathBuf> {
    let data = cena.dir.path().join("data");
    assert!(fs::create_dir_all(&data).is_ok());
    let caminhos: Vec<PathBuf> = nomes.iter().map(|nome| cena.work().join(nome)).collect();
    let marcas: String = caminhos
        .iter()
        .map(|caminho| {
            assert!(fs::write(caminho, "x").is_ok());
            let uri = gio::prelude::FileExt::uri(&gio::File::for_path(caminho));
            format!("<bookmark href=\"{uri}\" visited=\"2026-01-01T00:00:00Z\"/>")
        })
        .collect();
    assert!(
        fs::write(
            data.join("recently-used.xbel"),
            format!("<xbel>{marcas}</xbel>")
        )
        .is_ok()
    );
    caminhos
}

#[test]
fn remover_dos_recentes_tira_a_linha_e_mantem_o_arquivo() {
    let mut cena = Cena::nova();
    let caminhos = com_recentes(&cena, &["um.txt", "dois.txt"]);
    cena.mandar(Message::Sidebar(SidebarLocation::Recent));
    assert_eq!(cena.files.sidebar_items.len(), 2);
    cena.mandar(Message::ForgetRecent(0));
    assert_eq!(cena.files.sidebar_items.len(), 1);
    assert!(caminhos.iter().all(|caminho| caminho.exists()));
    assert!(cena.files.notice.is_some());
}

#[test]
fn limpar_recentes_esvazia_a_pagina_e_mantem_os_arquivos() {
    let mut cena = Cena::nova();
    let caminhos = com_recentes(&cena, &["um.txt", "dois.txt"]);
    cena.mandar(Message::Sidebar(SidebarLocation::Recent));
    cena.mandar(Message::ClearRecent);
    assert!(cena.files.sidebar_items.is_empty());
    assert_eq!(cena.files.sidebar_page, Some(SidebarLocation::Recent));
    assert!(caminhos.iter().all(|caminho| caminho.exists()));
}

#[test]
fn ocultar_recentes_pelo_menu_e_lembrado_ao_reabrir() {
    let mut cena = Cena::nova();
    let marcado = |cena: &Cena| {
        cena.files
            .menu_rows(Target::Background)
            .into_iter()
            .find_map(|row| match row {
                Row::Check {
                    action: Action::Toggle(Preference::ShowRecents),
                    checked,
                    ..
                } => Some(checked),
                _ => None,
            })
    };
    assert_eq!(marcado(&cena), Some(true));
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::Toggle(
        Preference::ShowRecents,
    )));
    assert_eq!(cena.files.recents, Recents::Hidden);
    assert_eq!(marcado(&cena), Some(false));
    assert_eq!(cena.reaberta().recents, Recents::Hidden);
}
