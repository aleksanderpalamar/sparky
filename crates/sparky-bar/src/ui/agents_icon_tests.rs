use std::path::PathBuf;

use sparky_theme::{Palette, Skin};

use super::agents_icon::{Picture, picture, tint};
use crate::domain::quota_alert::Alert;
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

#[test]
fn cor_do_icone_acompanha_o_aviso_do_limite() {
    let skin = Skin::new(Palette::from_colors(
        "background = \"#000000\"\nforeground = \"#ffffff\"\nred = \"#ff0000\"",
    ));
    assert_eq!(tint(&skin, Alert::Normal), skin.foreground);
    assert_eq!(tint(&skin, Alert::Critical), skin.urgent);
    let suave = tint(&skin, Alert::Attention);
    let meio = |a: f32, b: f32| (a + b) / 2.0;
    assert_eq!(suave.r, meio(skin.foreground.r, skin.urgent.r));
    assert_eq!(suave.g, meio(skin.foreground.g, skin.urgent.g));
    assert_eq!(suave.b, meio(skin.foreground.b, skin.urgent.b));
    assert_ne!(suave, skin.foreground);
    assert_ne!(suave, skin.urgent);
}
