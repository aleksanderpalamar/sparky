use std::path::PathBuf;

use super::agents_icon::{Picture, picture};
use crate::domain::tray::TrayIcon;

#[test]
fn usa_o_simbolico_do_tema_quando_existe() {
    let path = PathBuf::from("/tema/status/sparky-agents-symbolic.svg");
    assert_eq!(
        picture(Some(TrayIcon::Symbolic(path.clone()))),
        Picture::Vector(path)
    );
}

#[test]
fn volta_ao_glifo_quando_o_tema_nao_tem_o_icone() {
    assert_eq!(picture(None), Picture::Glyph);
    assert_eq!(picture(Some(TrayIcon::Missing)), Picture::Glyph);
    assert_eq!(
        picture(Some(TrayIcon::File(PathBuf::from(
            "/outro/sparky-agents.png"
        )))),
        Picture::Glyph
    );
}
