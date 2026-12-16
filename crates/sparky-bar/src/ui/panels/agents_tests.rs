use iced::{Point, Size, mouse};
use sparky_theme::Skin;

use super::agents::open_button;
use crate::app::message::Message;
use crate::domain::agents::AgentId;
use crate::ui::center_test_support::exercise;

#[test]
fn o_botao_com_icone_de_terminal_abre_o_agente() {
    let skin = Skin::default();
    let (pixels, mensagens) = exercise(
        open_button(&skin, AgentId::Codex),
        skin,
        Size::new(32.0, 28.0),
        Point::new(16.0, 14.0),
        mouse::Button::Left,
    );
    assert!(matches!(
        mensagens.as_slice(),
        [Message::AgentsLaunch(AgentId::Codex)]
    ));
    let cor = skin.foreground.into_rgba8();
    assert!(pixels.chunks_exact(4).any(|pixel| pixel == cor));
}
