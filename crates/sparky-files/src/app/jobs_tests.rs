use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::keyboard::key::Named;

use super::jobs::{Job, Origin, Work};
use super::message::Message;
use super::state::Mode;
use super::test_scene::Cena;
use super::test_tasks::concluir;
use crate::domain::clip::Clip;
use crate::domain::transfer::{Action, Progress};
use crate::view::status::progress;

fn com_conflito() -> (Cena, PathBuf) {
    let mut cena = Cena::nova();
    let fotos = cena.work().join("Fotos");
    fs::write(fotos.join("a.txt"), "antiga").unwrap();
    let clip = Clip::Copy(vec![cena.work().join("a.txt")]);
    let task = cena.files.transfer(clip, fotos.clone());
    concluir(&mut cena.files, task, 100);
    (cena, fotos)
}

#[test]
fn colar_comeca_em_segundo_plano_e_aceita_outra_operacao_independente() {
    let mut cena = Cena::nova();
    cena.tecla("G");
    cena.tecla("y");
    cena.tecla("p");
    let fotos = cena.work().join("Fotos");
    let _ = cena
        .files
        .transfer(Clip::Copy(vec![cena.work().join("a.txt")]), fotos);
    assert_eq!(cena.files.jobs.len(), 2);
    let ids: Vec<u64> = cena.files.jobs.iter().map(|job| job.id).collect();
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn esc_pede_o_cancelamento_da_operacao() {
    let mut cena = Cena::nova();
    let cancel = Arc::new(AtomicBool::new(false));
    cena.files.jobs.push(Job {
        id: 1,
        control: crate::transfer_job::Control {
            cancel: cancel.clone(),
            ..Default::default()
        },
        progress: Progress::default(),
        work: Work::Transfer(Action::Copy),
        origin: Origin::User,
        claim: Default::default(),
    });
    cena.nomeada(Named::Escape);
    cena.mandar(Message::Escape);
    assert!(cancel.load(Ordering::SeqCst));
}

#[test]
fn nome_existente_pergunta_antes_de_copiar() {
    let (cena, fotos) = com_conflito();
    let origem = cena.work().join("a.txt");
    assert!(matches!(&cena.files.mode, Mode::Conflict(pending) if pending.sources == [origem]));
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "antiga");
}

#[test]
fn pular_mantem_o_item_do_destino() {
    let (mut cena, fotos) = com_conflito();
    cena.tecla_concluida("p");
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "antiga");
    let aviso = cena
        .files
        .notice
        .as_ref()
        .map(|notice| notice.text().to_owned());
    assert_eq!(aviso.as_deref(), Some("Nenhum item copiado · 1 pulado"));
}

#[test]
fn manter_os_dois_cria_uma_copia_com_outro_nome() {
    let (mut cena, fotos) = com_conflito();
    cena.tecla_concluida("m");
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "antiga");
    assert_eq!(
        fs::read_to_string(fotos.join("a (cópia).txt")).unwrap(),
        "oi"
    );
}

#[test]
fn substituir_troca_o_item_e_guarda_o_antigo_na_lixeira() {
    let (mut cena, fotos) = com_conflito();
    cena.tecla_concluida("s");
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "oi");
    let lixeira = cena.dir.path().join("Trash/files/a.txt");
    assert_eq!(fs::read_to_string(lixeira).unwrap(), "antiga");
}

#[test]
fn barra_de_status_mostra_o_andamento() {
    let job = Job {
        id: 1,
        control: crate::transfer_job::Control::default(),
        progress: Progress {
            items_done: 1,
            items_total: 2,
            bytes_done: 30,
            bytes_total: 60,
        },
        work: Work::Transfer(Action::Move),
        origin: Origin::User,
        claim: Default::default(),
    };
    assert_eq!(progress(&job), "Movendo 1 de 2 · 50% · Esc cancela");
}

fn dois_conflitos() -> (Cena, PathBuf) {
    let mut cena = Cena::nova();
    let fotos = cena.work().join("Fotos");
    fs::write(cena.work().join("b.txt"), "nova b").unwrap();
    fs::write(fotos.join("a.txt"), "antiga a").unwrap();
    fs::write(fotos.join("b.txt"), "antiga b").unwrap();
    let clip = Clip::Copy(vec![cena.work().join("a.txt"), cena.work().join("b.txt")]);
    let task = cena.files.transfer(clip, fotos.clone());
    concluir(&mut cena.files, task, 100);
    (cena, fotos)
}

#[test]
fn cada_conflito_recebe_a_propria_decisao() {
    let (mut cena, fotos) = dois_conflitos();
    assert!(progress_conflito(&cena).contains("a.txt"));
    cena.tecla("s");
    assert!(matches!(cena.files.mode, Mode::Conflict(_)));
    assert!(progress_conflito(&cena).contains("b.txt"));
    cena.tecla_concluida("p");
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "oi");
    assert_eq!(fs::read_to_string(fotos.join("b.txt")).unwrap(), "antiga b");
}

#[test]
fn maiuscula_aplica_a_decisao_aos_restantes() {
    let (mut cena, fotos) = dois_conflitos();
    cena.tecla_concluida("M");
    assert_eq!(cena.files.mode, Mode::Browse);
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "antiga a");
    assert_eq!(
        fs::read_to_string(fotos.join("a (cópia).txt")).unwrap(),
        "oi"
    );
    assert_eq!(
        fs::read_to_string(fotos.join("b (cópia).txt")).unwrap(),
        "nova b"
    );
}

#[test]
fn esc_no_meio_das_decisoes_nao_copia_nada() {
    let (mut cena, fotos) = dois_conflitos();
    cena.tecla("s");
    cena.mandar(Message::Escape);
    assert_eq!(cena.files.mode, Mode::Browse);
    assert!(cena.files.jobs.is_empty());
    assert_eq!(fs::read_to_string(fotos.join("a.txt")).unwrap(), "antiga a");
}

fn progress_conflito(cena: &Cena) -> String {
    match &cena.files.mode {
        Mode::Conflict(pending) => crate::view::status::conflict(pending),
        _ => String::new(),
    }
}
