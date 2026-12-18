use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::context::{Action, Target};
use crate::domain::grid::ViewMode;
use crate::domain::zoom::{DEFAULT, Toward, ZoomStep};

fn ctrl(cena: &mut Cena, tecla: &str) {
    cena.mandar(Message::Key(Key::Character(tecla.into()), Modifiers::CTRL));
}

#[test]
fn ctrl_mais_amplia_ctrl_menos_reduz_e_ctrl_zero_restaura_a_grade() {
    let mut cena = Cena::nova();
    cena.files.resize(cena.files.size);
    let colunas = cena.files.layout.columns;
    ctrl(&mut cena, "=");
    ctrl(&mut cena, "+");
    assert_eq!(cena.files.zooms.grid, 150);
    assert!(cena.files.layout.columns < colunas);
    ctrl(&mut cena, "-");
    assert_eq!(cena.files.zooms.grid, 125);
    ctrl(&mut cena, "0");
    assert_eq!(cena.files.zooms.grid, DEFAULT);
    assert_eq!(cena.files.layout.columns, colunas);
}

#[test]
fn zoom_da_lista_nao_mexe_no_da_grade() {
    let mut cena = Cena::nova();
    cena.files.resize(cena.files.size);
    ctrl(&mut cena, "2");
    let linhas = cena.files.layout.rows;
    ctrl(&mut cena, "-");
    assert_eq!(cena.files.zooms.list, 75);
    assert_eq!(cena.files.zooms.grid, DEFAULT);
    assert!(cena.files.layout.rows > linhas);
    ctrl(&mut cena, "1");
    assert_eq!(cena.files.view_mode, ViewMode::Grid);
    assert_eq!(cena.files.zooms.list, 75);
}

#[test]
fn zoom_vale_para_todas_as_abas() {
    let mut cena = Cena::nova();
    ctrl(&mut cena, "=");
    ctrl(&mut cena, "t");
    assert_eq!(cena.files.zooms.grid, 125);
}

#[test]
fn ctrl_e_roda_do_mouse_ampliam_e_reduzem_sem_rolar() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    cena.mandar(Message::Wheel(-3.0, Toward::Up));
    assert_eq!(cena.files.zooms.grid, 125);
    cena.mandar(Message::Wheel(3.0, Toward::Down));
    cena.mandar(Message::Wheel(3.0, Toward::Down));
    assert_eq!(cena.files.zooms.grid, 75);
    assert_eq!(cena.files.viewport.top(), 0);
    cena.mandar(Message::Modifiers(Modifiers::empty()));
    cena.mandar(Message::Wheel(3.0, Toward::Down));
    assert_eq!(cena.files.zooms.grid, 75);
}

#[test]
fn ctrl_e_movimento_pequeno_do_touchpad_tambem_amplia() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    cena.mandar(Message::Wheel(0.0, Toward::Up));
    cena.mandar(Message::Wheel(0.0, Toward::Up));
    assert_eq!(cena.files.zooms.grid, 150);
    cena.mandar(Message::Wheel(0.0, Toward::Still));
    assert_eq!(cena.files.zooms.grid, 150);
}

#[test]
fn menu_da_area_vazia_amplia_restaura_e_reduz() {
    let mut cena = Cena::nova();
    let rows = cena.files.menu_rows(Target::Background);
    for passo in [ZoomStep::In, ZoomStep::Reset, ZoomStep::Out] {
        assert!(rows.iter().any(|row| row.offers(Action::Zoom(passo))));
    }
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::Zoom(ZoomStep::In)));
    assert_eq!(cena.files.zooms.grid, 125);
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::Zoom(ZoomStep::Reset)));
    assert_eq!(cena.files.zooms.grid, DEFAULT);
}
