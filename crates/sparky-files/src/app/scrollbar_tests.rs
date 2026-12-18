use std::fs;

use iced::Point;
use iced::keyboard::{Key, Modifiers};

use crate::app::message::Message;
use crate::app::test_scene::Cena;
use crate::domain::scrollbar::Leap;

fn pasta_cheia() -> Cena {
    let cena = Cena::nova();
    for numero in 0..300 {
        assert!(fs::write(cena.work().join(format!("item-{numero:03}.txt")), "oi").is_ok());
    }
    let mut cena = cena;
    cena.mandar(Message::FolderChanged);
    cena.files.resize(cena.files.size);
    cena
}

fn escondidas(cena: &Cena) -> usize {
    let span = cena.files.bar_span();
    span.total - span.visible
}

fn arrastar(cena: &mut Cena, de: f32, ate: f32) {
    cena.mandar(Message::Pointer(Point::new(900.0, de)));
    cena.mandar(Message::BarGrab);
    cena.mandar(Message::Pointer(Point::new(900.0, ate)));
}

#[test]
fn arrastar_a_barra_ate_o_fim_mostra_o_fim_da_grade() {
    let mut cena = pasta_cheia();
    assert!(escondidas(&cena) > 0);
    let trilho = cena.files.bar_track();
    arrastar(&mut cena, 100.0, 100.0 + trilho);
    assert_eq!(cena.files.viewport.top(), escondidas(&cena));
    cena.mandar(Message::Released);
    cena.mandar(Message::Pointer(Point::new(900.0, 0.0)));
    assert_eq!(cena.files.viewport.top(), escondidas(&cena));
}

#[test]
fn clicar_no_trilho_pula_uma_pagina() {
    let mut cena = pasta_cheia();
    let pagina = cena.files.viewport.rows();
    cena.mandar(Message::BarLeap(Leap::Down));
    assert_eq!(cena.files.viewport.top(), pagina);
    cena.mandar(Message::BarLeap(Leap::Up));
    assert_eq!(cena.files.viewport.top(), 0);
}

#[test]
fn a_lista_tambem_rola_pela_barra() {
    let mut cena = pasta_cheia();
    cena.mandar(Message::Key(Key::Character("2".into()), Modifiers::CTRL));
    let trilho = cena.files.bar_track();
    let puxador = cena
        .files
        .bar_span()
        .thumb(trilho)
        .map(|barra| barra.length);
    let folga = trilho - puxador.unwrap_or(trilho);
    arrastar(&mut cena, 50.0, 50.0 + folga / 2.0);
    let meio = escondidas(&cena) / 2;
    assert!(cena.files.viewport.top().abs_diff(meio) <= 1);
}

#[test]
fn pasta_pequena_nao_mostra_barra() {
    let cena = Cena::nova();
    assert_eq!(cena.files.bar_span().thumb(cena.files.bar_track()), None);
}

#[test]
fn rodinha_do_mouse_desce_a_grade_tres_linhas_por_giro() {
    use iced::mouse::ScrollDelta;
    let mut cena = pasta_cheia();
    let giro = ScrollDelta::Pixels { x: 0.0, y: -15.0 };
    cena.mandar(crate::view::wheel::message(giro));
    assert_eq!(cena.files.viewport.top(), 3);
    cena.mandar(crate::view::wheel::message(giro));
    assert_eq!(cena.files.viewport.top(), 6);
    cena.mandar(crate::view::wheel::message(ScrollDelta::Pixels {
        x: 0.0,
        y: 15.0,
    }));
    assert_eq!(cena.files.viewport.top(), 3);
}

#[test]
fn rodinha_do_mouse_desce_a_lista() {
    use iced::mouse::ScrollDelta;
    let mut cena = pasta_cheia();
    cena.mandar(Message::Key(Key::Character("2".into()), Modifiers::CTRL));
    for _ in 0..6 {
        cena.mandar(crate::view::wheel::message(ScrollDelta::Pixels {
            x: 0.0,
            y: -2.5,
        }));
    }
    assert_eq!(cena.files.viewport.top(), 3);
}

#[test]
fn selecao_por_arraste_usa_a_largura_da_grade_sem_a_barra() {
    use crate::domain::grid::ViewMode;
    use crate::view::style::{SCROLLBAR_WIDTH, cells_for, layout_for, metrics};
    use sparky_ui::style::{PADDING, SIDEBAR_WIDTH, SPACING};
    let cena = pasta_cheia();
    let tamanho = cena.files.size;
    let medidas = metrics(cena.files.zooms);
    let grade = layout_for(ViewMode::Grid, tamanho, medidas);
    let (celulas, _) = cells_for(ViewMode::Grid, tamanho, medidas, grade, 0);
    let ocupada = celulas.width * grade.columns as f32 + SPACING * (grade.columns - 1) as f32;
    let desenhada = tamanho.width - SIDEBAR_WIDTH - SCROLLBAR_WIDTH - PADDING * 2.0;
    assert!((ocupada - desenhada).abs() < 0.01);
    assert!(grade.columns as f32 * (medidas.tile_width + SPACING) - SPACING <= desenhada);
}
