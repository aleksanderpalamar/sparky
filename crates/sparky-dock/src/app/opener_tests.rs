use super::message::Message;
use super::test_support::{Memory, Started, dock};
use super::update::update;
use crate::domain::opener::launch;

#[test]
fn clicar_no_lancador_abre_o_padrao_e_depois_o_configurado() {
    let started = Started::default();
    let mut dock = dock(&Memory::default(), &started, Vec::new());
    dock.menu = Some("firefox".to_owned());
    let _ = update(&mut dock, Message::OpenLauncher);
    assert_eq!(dock.menu, None);
    let _ = update(&mut dock, Message::Launcher("rofi -show drun".to_owned()));
    let _ = update(&mut dock, Message::OpenLauncher);
    assert_eq!(
        *started.0.borrow(),
        vec![launch("sparky-launcher"), launch("rofi -show drun")]
    );
}

#[test]
fn o_lancador_nao_entra_na_lista_de_fixados() {
    let memory = Memory::default();
    let mut dock = dock(&memory, &Started::default(), Vec::new());
    let _ = update(&mut dock, Message::OpenLauncher);
    assert_eq!(*memory.saves.borrow(), 0);
    assert!(dock.entries().is_empty());
}
