use sparky_theme::{Palette, Rgb};

use crate::gtk::{MARK, Version, stylesheet};

fn roxa() -> Palette {
    Palette {
        background: Rgb::new(0x1f, 0x15, 0x30),
        lighter_background: Rgb::new(0x33, 0x25, 0x4d),
        accent: Rgb::new(0xff, 0x6f, 0xae),
        urgent: Rgb::new(0xff, 0x53, 0x70),
        ..Palette::SPARKY
    }
}

#[test]
fn o_css_usa_as_cores_do_tema() {
    let css = stylesheet(&roxa(), Version::Three);
    assert!(css.contains("@define-color sparky_background #1f1530;"));
    assert!(css.contains("@define-color sparky_raised #33254d;"));
    assert!(css.contains("@define-color sparky_accent #ff6fae;"));
    assert!(css.contains("@define-color sparky_urgent #ff5370;"));
}

#[test]
fn o_css_comeca_pela_marca_do_sparky() {
    assert!(stylesheet(&roxa(), Version::Three).starts_with(MARK));
}

#[test]
fn cantos_retos_e_fonte_do_sparky() {
    let css = stylesheet(&roxa(), Version::Three);
    assert!(css.contains("border-radius: 0;"));
    assert!(css.contains("font-family: \"JetBrainsMono Nerd Font\";"));
}

#[test]
fn as_cores_do_libadwaita_seguem_o_tema() {
    let css = stylesheet(&roxa(), Version::Three);
    for name in [
        "window_bg_color",
        "accent_bg_color",
        "destructive_color",
        "dialog_bg_color",
        "headerbar_bg_color",
    ] {
        assert!(css.contains(&format!("@define-color {name} ")), "{name}");
    }
}

#[test]
fn a_acao_destrutiva_fica_na_cor_de_alerta() {
    let css = stylesheet(&roxa(), Version::Three);
    assert!(css.contains("button.destructive-action label { color: @sparky_urgent; }"));
}

#[test]
fn nenhum_marcador_fica_sem_valor() {
    let css = stylesheet(&roxa(), Version::Three);
    for token in [
        "{background}",
        "{raised}",
        "{foreground}",
        "{dim}",
        "{accent}",
        "{selection}",
        "{muted}",
        "{urgent}",
        "{font}",
    ] {
        assert!(!css.contains(token), "{token}");
    }
}

#[test]
fn o_gtk_4_nao_recebe_propriedade_que_so_o_gtk_3_conhece() {
    assert!(stylesheet(&roxa(), Version::Three).contains("-gtk-outline-radius: 0;"));
    assert!(!stylesheet(&roxa(), Version::Four).contains("-gtk-outline-radius"));
}

#[test]
fn o_dialogo_do_gtk_4_tambem_fica_sem_a_faixa_de_titulo() {
    let css = stylesheet(&roxa(), Version::Four);
    assert!(css.contains("window.dialog.message .titlebar"));
    assert!(css.starts_with(MARK));
}
