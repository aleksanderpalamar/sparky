use iced::{Point, Size, mouse};
use sparky_theme::Skin;

use super::agents::open_button;
use crate::app::message::Message;
use crate::domain::agents::AgentId;
use crate::domain::tray::TrayIcon;
use crate::ui::center_test_support::exercise;

const QUADRADO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16"><rect width="16" height="16" fill="#000"/></svg>"##;

#[test]
fn o_botao_com_icone_de_terminal_abre_o_agente() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let icone = pasta.path().join("sparky-terminal-symbolic.svg");
    std::fs::write(&icone, QUADRADO).expect("ícone de teste");
    let skin = Skin::default();
    let (pixels, mensagens) = exercise(
        open_button(&skin, AgentId::Codex, Some(TrayIcon::Symbolic(icone))),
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
