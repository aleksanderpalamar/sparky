use std::fs;
use std::time::SystemTime;

use chrono::{Local, NaiveDate, TimeZone};

use super::message::{Message, TrashEvent};
use super::test_scene::Cena;
use crate::adapters::home_trash::HomeTrash;
use crate::domain::order::{SortDirection, SortKey};

fn quando(dia: u32) -> SystemTime {
    let Some(momento) =
        NaiveDate::from_ymd_opt(2026, 1, dia).and_then(|data| data.and_hms_opt(10, 0, 0))
    else {
        panic!("data invalida")
    };
    let Some(local) = Local.from_local_datetime(&momento).single() else {
        panic!("hora local ambigua")
    };
    SystemTime::from(local)
}

fn descartar(cena: &Cena, nome: &str, dia: u32) {
    let lixeira = HomeTrash::new(cena.dir.path().join("Trash"));
    let caminho = cena.work().join(nome);
    assert!(fs::write(&caminho, nome).is_ok());
    assert!(lixeira.put(&caminho).is_ok());
    let registro = cena
        .dir
        .path()
        .join("Trash/info")
        .join(format!("{nome}.trashinfo"));
    let texto = fs::read_to_string(&registro).unwrap_or_default();
    let data = format!("DeletionDate=2026-01-{dia:02}T10:00:00");
    let trocado: String = texto
        .lines()
        .map(|linha| match linha.starts_with("DeletionDate=") {
            true => data.clone(),
            false => linha.to_owned(),
        })
        .map(|linha| linha + "\n")
        .collect();
    assert!(fs::write(registro, trocado).is_ok());
}

#[test]
fn a_lixeira_mostra_e_ordena_pela_data_de_exclusao() {
    let mut cena = Cena::nova();
    descartar(&cena, "velho.txt", 5);
    descartar(&cena, "novo.txt", 20);
    descartar(&cena, "meio.txt", 10);
    cena.mandar(Message::Trash(TrashEvent::Open));
    cena.mandar(Message::Sort(SortKey::Modified));
    assert_eq!(
        cena.files.listing.order().direction,
        SortDirection::Ascending
    );
    let nomes: Vec<_> = cena
        .files
        .listing
        .visible()
        .map(|item| item.name.clone())
        .collect();
    assert_eq!(nomes, ["velho.txt", "meio.txt", "novo.txt"]);
    let primeiro = cena.files.listing.get(0).and_then(|item| item.modified());
    assert_eq!(primeiro, Some(quando(5)));
}

#[test]
fn fora_da_lixeira_a_coluna_continua_sendo_a_modificacao() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Sort(SortKey::Modified));
    let arquivo = cena
        .files
        .listing
        .visible()
        .find(|item| item.name == "a.txt")
        .and_then(|item| item.modified());
    let disco = fs::metadata(cena.work().join("a.txt"))
        .and_then(|meta| meta.modified())
        .ok();
    assert_eq!(arquivo, disco);
}
