use std::time::{Duration, Instant};

use super::message::Message;
use super::state::Dock;
use super::test_support::{Memory, Started, dock};
use super::update::update;
use crate::domain::presence::Seen;
use crate::domain::support::app;

fn ready() -> Dock {
    let mut dock = dock(&Memory::default(), &Started::default(), Vec::new());
    let _ = update(
        &mut dock,
        Message::Catalog(vec![
            app("firefox", "Firefox"),
            app("sparky-files", "Arquivos"),
        ]),
    );
    dock
}

fn opened() -> Vec<Seen> {
    vec![Seen {
        id: 1,
        origin: sparky_xdg::origin::Origin::Native,
        app_id: "firefox".to_owned(),
        focused: true,
        visible: true,
    }]
}

fn click(dock: &mut Dock, id: &str) -> Instant {
    let _ = update(dock, Message::Press(id.to_owned()));
    let clicked = Instant::now();
    let _ = update(dock, Message::Release);
    clicked
}

fn at(dock: &mut Dock, clicked: Instant, seconds: f32) {
    let _ = update(
        dock,
        Message::Frame(clicked + Duration::from_secs_f32(seconds)),
    );
}

#[test]
fn clicar_num_app_fechado_faz_o_icone_pular() {
    let mut dock = ready();
    let clicked = click(&mut dock, "firefox");
    assert!(super::animate::animating(&dock));
    at(&mut dock, clicked, 0.3);
    assert!(dock.lift("firefox") > 0.9, "{}", dock.lift("firefox"));
    assert_eq!(dock.lift("sparky-files"), 0.0);
}

#[test]
fn app_ja_aberto_nao_pula_ao_receber_o_foco() {
    let mut dock = ready();
    let _ = update(&mut dock, Message::Windows(opened()));
    let clicked = click(&mut dock, "firefox");
    at(&mut dock, clicked, 0.3);
    assert_eq!(dock.lift("firefox"), 0.0);
}

#[test]
fn janela_aberta_para_o_pulo_ao_fim_do_salto_atual() {
    let mut dock = ready();
    let clicked = click(&mut dock, "firefox");
    at(&mut dock, clicked, 0.4);
    let _ = update(&mut dock, Message::Windows(opened()));
    at(&mut dock, clicked, 0.5);
    assert!(dock.lift("firefox") > 0.0);
    at(&mut dock, clicked, 0.7);
    assert_eq!(dock.lift("firefox"), 0.0);
    assert!(dock.hops.is_empty());
}

#[test]
fn sem_janela_o_pulo_desiste_depois_de_dez_segundos() {
    let mut dock = ready();
    let clicked = click(&mut dock, "firefox");
    at(&mut dock, clicked, 9.0);
    assert!(!dock.hops.is_empty());
    at(&mut dock, clicked, 10.1);
    assert!(dock.hops.is_empty());
    assert_eq!(dock.lift("firefox"), 0.0);
}

#[test]
fn o_lancador_nao_pula() {
    let mut dock = ready();
    let _ = update(&mut dock, Message::OpenLauncher);
    assert!(dock.hops.is_empty());
}
