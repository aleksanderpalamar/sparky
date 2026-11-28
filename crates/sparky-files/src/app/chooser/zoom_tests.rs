use iced::keyboard::{Key, Modifiers};

use super::ChooserEvent;
use super::test_support::{abrir, caminhos, cena, mandar};
use crate::app::message::Message;
use crate::domain::choice::Purpose;

#[test]
fn seletor_aceita_o_zoom_pelo_teclado() {
    let (mut cena, _) = cena(abrir(), Vec::new());
    mandar(
        &mut cena,
        Message::Key(Key::Character("=".into()), Modifiers::CTRL),
    );
    assert_eq!(cena.files.zooms.grid, 125);
}

#[test]
fn zoom_no_seletor_de_pastas_nao_muda_a_pasta_devolvida() {
    let (mut cena, respostas) = cena(
        Purpose::Open {
            multiple: false,
            directory: true,
        },
        Vec::new(),
    );
    for tecla in ["=", "-", "0"] {
        mandar(
            &mut cena,
            Message::Key(Key::Character(tecla.into()), Modifiers::CTRL),
        );
    }
    mandar(&mut cena, Message::Chooser(ChooserEvent::Accept));
    assert_eq!(caminhos(&respostas), vec![vec![cena.work()]]);
}
