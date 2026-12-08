use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use sparky_theme::{Palette, TerminalPalette};

use super::catalog::{Context, all};
use super::paint::Paint;

fn shipped() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/icons/hicolor/scalable/apps")
}

#[test]
fn os_icones_de_app_do_sistema_sao_os_modelos_na_paleta_padrao() {
    let paint = Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY);
    for icon in all().iter().filter(|icon| icon.context == Context::Apps) {
        let path = shipped().join(format!("{}.svg", icon.name));
        let gravado = fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(gravado, paint.fill(icon.template), "{}", path.display());
    }
}

#[test]
fn o_sistema_nao_traz_icone_de_app_fora_do_catalogo() {
    let esperados: BTreeSet<String> = all()
        .iter()
        .filter(|icon| icon.context == Context::Apps)
        .map(|icon| format!("{}.svg", icon.name))
        .collect();
    let gravados: BTreeSet<String> = fs::read_dir(shipped())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entrada| entrada.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(gravados, esperados);
}
