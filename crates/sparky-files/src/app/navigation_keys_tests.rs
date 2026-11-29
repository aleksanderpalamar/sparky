use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use crate::app::keys::{Command, browse, locating};

fn letra(text: &str) -> Option<Command> {
    browse(&Key::Character(text.into()), Modifiers::empty())
}

#[test]
fn alt_e_setas_navegam_no_historico_sem_mudar_backspace_e_espaco() {
    let named = |key, modifiers| browse(&Key::Named(key), modifiers);
    assert_eq!(named(Named::ArrowLeft, Modifiers::ALT), Some(Command::Back));
    assert_eq!(
        named(Named::ArrowRight, Modifiers::ALT),
        Some(Command::Forward)
    );
    assert_eq!(
        named(Named::ArrowLeft, Modifiers::empty()),
        Some(Command::Left)
    );
    assert_eq!(
        named(Named::Backspace, Modifiers::empty()),
        Some(Command::Parent)
    );
    assert_eq!(named(Named::Space, Modifiers::empty()), Some(Command::Mark));
}

#[test]
fn ctrl_l_edita_o_local_e_tab_completa_so_no_campo_do_local() {
    assert_eq!(
        browse(&Key::Character("l".into()), Modifiers::CTRL),
        Some(Command::EditLocation)
    );
    assert_eq!(letra("l"), Some(Command::Open));
    let tab = |modifiers| locating(&Key::Named(Named::Tab), modifiers);
    assert_eq!(tab(Modifiers::empty()), Some(Command::Complete(true)));
    assert_eq!(tab(Modifiers::SHIFT), Some(Command::Complete(false)));
}

#[test]
fn ctrl_e_shift_enter_abrem_em_nova_aba_e_janela_sem_mudar_enter() {
    let enter = |modifiers| browse(&Key::Named(Named::Enter), modifiers);
    assert_eq!(enter(Modifiers::CTRL), Some(Command::OpenInNewTab));
    assert_eq!(enter(Modifiers::SHIFT), Some(Command::OpenInNewWindow));
    assert_eq!(enter(Modifiers::empty()), Some(Command::Open));
    assert_eq!(enter(Modifiers::ALT), Some(Command::Properties));
}

#[test]
fn shift_com_setas_e_paginas_estende_a_selecao_sem_mudar_os_atalhos_com_shift() {
    use crate::app::keys::Reach;
    use crate::domain::grid::Direction;
    let shift = |key| browse(&Key::Named(key), Modifiers::SHIFT);
    assert_eq!(
        shift(Named::ArrowDown),
        Some(Command::Extend(Reach::Toward(Direction::Down)))
    );
    assert_eq!(
        shift(Named::ArrowLeft),
        Some(Command::Extend(Reach::Toward(Direction::Left)))
    );
    assert_eq!(shift(Named::PageUp), Some(Command::Extend(Reach::PageUp)));
    assert_eq!(shift(Named::Home), Some(Command::Extend(Reach::First)));
    assert_eq!(shift(Named::End), Some(Command::Extend(Reach::Last)));
    assert_eq!(shift(Named::Delete), Some(Command::Delete));
    assert_eq!(shift(Named::Enter), Some(Command::OpenInNewWindow));
    let ctrl_shift = browse(&Key::Named(Named::Tab), Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(ctrl_shift, Some(Command::PreviousTab));
}

#[test]
fn ctrl_com_mais_menos_e_zero_controlam_o_zoom_sem_tirar_ctrl_1_e_ctrl_2() {
    use crate::domain::grid::ViewMode;
    use crate::domain::zoom::ZoomStep;
    let ctrl = |text: &str| browse(&Key::Character(text.into()), Modifiers::CTRL);
    assert_eq!(ctrl("="), Some(Command::Zoom(ZoomStep::In)));
    assert_eq!(ctrl("+"), Some(Command::Zoom(ZoomStep::In)));
    assert_eq!(ctrl("-"), Some(Command::Zoom(ZoomStep::Out)));
    assert_eq!(ctrl("0"), Some(Command::Zoom(ZoomStep::Reset)));
    assert_eq!(ctrl("1"), Some(Command::View(ViewMode::Grid)));
    assert_eq!(ctrl("2"), Some(Command::View(ViewMode::List)));
}
