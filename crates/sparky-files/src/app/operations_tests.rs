use std::fs;
use std::path::PathBuf;

use iced::Task;
use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::jobs::JobEvent;
use super::message::{Message, OperationsEvent};
use super::state::Mode;
use super::test_scene::Cena;
use super::test_tasks::concluir;
use crate::domain::clip::Clip;
use crate::domain::context::{Action, Target};
use crate::domain::transfer::{Ending, Progress};
use crate::view::status::running;

fn destinos(cena: &Cena) -> [PathBuf; 2] {
    let [a, b] = ["A", "B"].map(|nome| cena.work().join(nome));
    assert!(fs::create_dir(&a).is_ok() && fs::create_dir(&b).is_ok());
    [a, b]
}

fn copia(cena: &Cena) -> Clip {
    Clip::Copy(vec![cena.work().join("a.txt")])
}

#[test]
fn duas_copias_rodam_juntas_e_vao_para_o_historico() {
    let mut cena = Cena::nova();
    let [a, b] = destinos(&cena);
    let primeira = cena.files.transfer(copia(&cena), a.clone());
    let segunda = cena.files.transfer(copia(&cena), b.clone());
    assert_eq!(cena.files.jobs.len(), 2);
    concluir(&mut cena.files, Task::batch([primeira, segunda]), 200);
    assert!(a.join("a.txt").exists() && b.join("a.txt").exists());
    assert!(cena.files.jobs.is_empty());
    assert_eq!(cena.files.finished.len(), 2);
    assert!(
        cena.files
            .finished
            .iter()
            .all(|feita| feita.ending == Ending::Finished)
    );
}

#[test]
fn o_andamento_chega_na_operacao_certa() {
    let mut cena = Cena::nova();
    let [a, b] = destinos(&cena);
    let _ = cena.files.transfer(copia(&cena), a);
    let _ = cena.files.transfer(copia(&cena), b);
    let segunda = cena.files.jobs[1].id;
    let andamento = Progress {
        items_done: 1,
        items_total: 2,
        bytes_done: 5,
        bytes_total: 10,
    };
    cena.mandar(Message::Job(segunda, JobEvent::Progress(andamento)));
    assert_eq!(cena.files.jobs[0].progress, Progress::default());
    assert_eq!(cena.files.jobs[1].progress, andamento);
    assert_eq!(running(&cena.files.jobs), "2 operações em andamento · 50%");
}

#[test]
fn cancelar_uma_operacao_nao_para_a_outra() {
    let mut cena = Cena::nova();
    let [a, b] = destinos(&cena);
    let _ = cena.files.transfer(copia(&cena), a);
    let _ = cena.files.transfer(copia(&cena), b);
    let primeira = cena.files.jobs[0].id;
    cena.mandar(Message::Operations(OperationsEvent::Cancel(primeira)));
    let pedidos: Vec<bool> = cena
        .files
        .jobs
        .iter()
        .map(|job| job.control.cancelled())
        .collect();
    assert_eq!(pedidos, [true, false]);
}

#[test]
fn cancelada_antes_de_comecar_deixa_origem_e_destino_como_estavam() {
    let mut cena = Cena::nova();
    let [a, _] = destinos(&cena);
    let tarefa = cena
        .files
        .transfer(Clip::Cut(vec![cena.work().join("a.txt")]), a.clone());
    let id = cena.files.jobs[0].id;
    cena.files.cancel_job_id(id);
    concluir(&mut cena.files, tarefa, 100);
    assert_eq!(
        fs::read_to_string(cena.work().join("a.txt"))
            .ok()
            .as_deref(),
        Some("oi")
    );
    assert!(!a.join("a.txt").exists());
    assert_eq!(
        cena.files.finished.last().map(|feita| feita.ending.clone()),
        Some(Ending::Cancelled)
    );
}

#[test]
fn painel_abre_pelo_status_e_pelo_menu_e_limpa_o_historico() {
    let mut cena = Cena::nova();
    let [a, _] = destinos(&cena);
    let tarefa = cena.files.transfer(copia(&cena), a);
    concluir(&mut cena.files, tarefa, 100);
    let rows = cena.files.menu_rows(Target::Background);
    assert!(rows.iter().any(|row| row.offers(Action::Operations)));
    cena.mandar(Message::Operations(OperationsEvent::Open));
    assert!(cena.files.operations);
    cena.mandar(Message::Operations(OperationsEvent::ClearHistory));
    assert!(cena.files.finished.is_empty());
    cena.mandar(Message::Escape);
    assert!(!cena.files.operations);
    let rows = cena.files.menu_rows(Target::Background);
    assert!(rows.iter().any(|row| row.is_disabled(Action::Operations)));
}

#[test]
fn pausar_e_retomar_mudam_so_a_operacao_escolhida() {
    let mut cena = Cena::nova();
    let [a, b] = destinos(&cena);
    let _ = cena.files.transfer(copia(&cena), a);
    let _ = cena.files.transfer(copia(&cena), b);
    let primeira = cena.files.jobs[0].id;
    cena.mandar(Message::Operations(OperationsEvent::Pause(primeira)));
    let pausadas: Vec<bool> = cena
        .files
        .jobs
        .iter()
        .map(|job| job.control.is_paused())
        .collect();
    assert_eq!(pausadas, [true, false]);
    cena.mandar(Message::Operations(OperationsEvent::Resume(primeira)));
    assert!(!cena.files.jobs[0].control.is_paused());
}

#[test]
fn cancelar_durante_a_pausa_mantem_a_origem_e_nao_cria_o_destino() {
    let mut cena = Cena::nova();
    let [a, _] = destinos(&cena);
    let tarefa = cena
        .files
        .transfer(Clip::Cut(vec![cena.work().join("a.txt")]), a.clone());
    let id = cena.files.jobs[0].id;
    cena.mandar(Message::Operations(OperationsEvent::Pause(id)));
    let controle = cena.files.jobs[0].control.clone();
    let cancelar = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(100));
        controle
            .cancel
            .store(true, std::sync::atomic::Ordering::SeqCst);
    });
    concluir(&mut cena.files, tarefa, 100);
    assert!(cancelar.join().is_ok());
    assert_eq!(
        fs::read_to_string(cena.work().join("a.txt"))
            .ok()
            .as_deref(),
        Some("oi")
    );
    assert!(!a.join("a.txt").exists());
    assert_eq!(
        cena.files.finished.last().map(|feita| feita.ending.clone()),
        Some(Ending::Cancelled)
    );
}

#[test]
fn painel_aberto_segura_os_atalhos_da_lista() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    cena.mandar(Message::Operations(OperationsEvent::Open));
    cena.mandar(Message::Key(Key::Named(Named::Delete), Modifiers::SHIFT));
    assert_eq!(cena.files.mode, Mode::Browse);
    assert!(cena.work().join("a.txt").exists());
}

#[test]
fn recortar_de_novo_o_que_ja_esta_sendo_movido_e_recusado() {
    let mut cena = Cena::nova();
    let [a, b] = destinos(&cena);
    let origem = Clip::Cut(vec![cena.work().join("a.txt")]);
    let _ = cena.files.transfer(origem.clone(), a);
    let _ = cena.files.transfer(origem, b);
    assert_eq!(cena.files.jobs.len(), 1);
    assert!(cena.files.notice.is_some());
}
