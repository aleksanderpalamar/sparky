use std::path::Path;

use sparky_theme::{Palette, Rgb};

use crate::qt::{colors, settings, stylesheet};

fn roxa() -> Palette {
    Palette {
        background: Rgb::new(0x1f, 0x15, 0x30),
        lighter_background: Rgb::new(0x33, 0x25, 0x4d),
        foreground: Rgb::new(0xf6, 0xe9, 0xf2),
        selection: Rgb::new(0x57, 0x45, 0x79),
        accent: Rgb::new(0xff, 0x6f, 0xae),
        ..Palette::SPARKY
    }
}

fn papeis(scheme: &str, key: &str) -> Vec<String> {
    scheme
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{key}=")))
        .map(|list| list.split(", ").map(str::to_owned).collect())
        .unwrap_or_default()
}

#[test]
fn o_esquema_tem_os_21_papeis_do_qt_nos_tres_estados() {
    let scheme = colors(&roxa());
    assert!(scheme.starts_with("[ColorScheme]\n"));
    for key in ["active_colors", "inactive_colors", "disabled_colors"] {
        assert_eq!(papeis(&scheme, key).len(), 21, "{key}");
    }
}

#[test]
fn janela_base_botao_e_destaque_vem_do_tema() {
    let ativos = papeis(&colors(&roxa()), "active_colors");
    assert_eq!(ativos[0], "#fff6e9f2");
    assert_eq!(ativos[1], "#ff574579");
    assert_eq!(ativos[9], "#ff1f1530");
    assert_eq!(ativos[10], "#ff33254d");
    assert_eq!(ativos[12], "#ff574579");
    assert_eq!(ativos[14], "#ffff6fae");
}

#[test]
fn texto_desativado_usa_a_cor_apagada() {
    let palette = roxa();
    let desativados = papeis(&colors(&palette), "disabled_colors");
    let apagada = format!("#ff{}", &palette.muted.hex()[1..]);
    assert_eq!(desativados[0], apagada);
    assert_eq!(desativados[6], apagada);
}

#[test]
fn o_estilo_tem_cantos_retos_e_as_cores_do_tema() {
    let qss = stylesheet(&roxa());
    assert!(qss.contains("border-radius: 0;"));
    assert!(qss.contains("background: #574579;"));
    assert!(qss.contains("border-color: #ff6fae;"));
}

#[test]
fn a_configuracao_aponta_para_o_esquema_e_o_estilo_do_sparky() {
    let conf = settings(
        Path::new("/c/qt6ct/colors/sparky.conf"),
        Path::new("/c/qt6ct/qss/sparky.qss"),
    );
    assert!(conf.contains("color_scheme_path=/c/qt6ct/colors/sparky.conf\n"));
    assert!(conf.contains("custom_palette=true\n"));
    assert!(conf.contains("style=Fusion\n"));
    assert!(conf.contains("stylesheets=/c/qt6ct/qss/sparky.qss\n"));
}

#[test]
fn botao_desativado_nao_parece_clicavel() {
    let qss = stylesheet(&roxa());
    let regra = qss
        .lines()
        .find(|line| line.starts_with("QPushButton:disabled"))
        .unwrap_or_default();
    assert!(
        regra.contains(&format!("color: {};", roxa().muted.hex())),
        "{regra}"
    );
    assert!(
        regra.contains(&format!("background: {};", roxa().background.hex())),
        "{regra}"
    );
}
