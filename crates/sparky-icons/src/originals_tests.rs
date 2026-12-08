use std::fs;
use std::path::Path;

use sparky_xdg::desktop_entry::DesktopEntry;
use sparky_xdg::icons::IconTheme;

use super::originals::{originals_from, originals_from_roots};
use super::third_party::Format;

fn entry(icon: &str) -> DesktopEntry {
    let text = format!("[Desktop Entry]\nType=Application\nName=App\nExec=app\nIcon={icon}\n");
    DesktopEntry::parse(&text).unwrap_or_else(|| panic!("entrada invalida"))
}

fn hicolor(root: &Path) -> IconTheme {
    let apps = root.join("hicolor/scalable/apps");
    fs::create_dir_all(&apps).unwrap_or_default();
    fs::write(
        root.join("hicolor/index.theme"),
        "[Icon Theme]\nDirectories=scalable/apps\n\n[scalable/apps]\nSize=64\nType=Scalable\n",
    )
    .unwrap_or_default();
    fs::write(apps.join("firefox.svg"), "<svg/>").unwrap_or_default();
    IconTheme::with_size(vec![root.to_path_buf()], "hicolor", 256)
}

#[test]
fn le_o_original_do_tema_hicolor_dos_pixmaps_ou_do_caminho() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("pasta temporaria");
    };
    let theme = hicolor(dir.path());
    let pixmaps = dir.path().join("pixmaps");
    fs::create_dir_all(&pixmaps).unwrap_or_default();
    fs::write(pixmaps.join("vscode.png"), [1u8, 2, 3]).unwrap_or_default();
    let solto = dir.path().join("webstorm.svg");
    fs::write(&solto, "<svg id='ws'/>").unwrap_or_default();
    let entradas = vec![
        ("firefox".to_owned(), entry("firefox")),
        ("code".to_owned(), entry("vscode")),
        (
            "jetbrains-webstorm".to_owned(),
            entry(&solto.to_string_lossy()),
        ),
        ("org.gnome.Calculator".to_owned(), entry("firefox")),
    ];
    let achados = originals_from(entradas, &theme, &[pixmaps]);
    let resumo: Vec<(&str, Format, usize)> = achados
        .iter()
        .map(|original| {
            (
                original.name.as_str(),
                original.format,
                original.bytes.len(),
            )
        })
        .collect();
    assert_eq!(
        resumo,
        vec![
            ("firefox", Format::Svg, 6),
            ("vscode", Format::Png, 3),
            ("jetbrains-webstorm", Format::Svg, 14),
        ]
    );
}

#[test]
fn app_sem_icone_encontrado_fica_de_fora_e_nomes_repetidos_contam_uma_vez() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("pasta temporaria");
    };
    let theme = hicolor(dir.path());
    let entradas = vec![
        ("firefox".to_owned(), entry("firefox")),
        ("org.mozilla.firefox".to_owned(), entry("firefox")),
        ("steam".to_owned(), entry("steam")),
    ];
    let nomes: Vec<String> = originals_from(entradas, &theme, &[])
        .into_iter()
        .map(|original| original.name)
        .collect();
    assert_eq!(nomes, vec!["firefox".to_owned()]);
}

#[test]
fn prefere_o_vetor_quando_o_app_traz_svg_e_png() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("pasta temporaria");
    };
    let raiz = dir.path();
    for pasta in ["scalable/apps", "256x256/apps"] {
        fs::create_dir_all(raiz.join("hicolor").join(pasta)).unwrap_or_default();
    }
    fs::write(
        raiz.join("hicolor/index.theme"),
        "[Icon Theme]\nDirectories=256x256/apps,scalable/apps\n\n[256x256/apps]\nSize=256\n\n[scalable/apps]\nSize=64\nType=Scalable\n",
    )
    .unwrap_or_default();
    fs::write(raiz.join("hicolor/256x256/apps/firefox.png"), [1u8]).unwrap_or_default();
    fs::write(raiz.join("hicolor/scalable/apps/firefox.svg"), "<svg/>").unwrap_or_default();
    let theme = IconTheme::with_size(vec![raiz.to_path_buf()], "hicolor", 256);
    let achados = originals_from_roots(
        vec![("firefox".to_owned(), entry("firefox"))],
        &theme,
        &[raiz.to_path_buf()],
        &[],
    );
    assert_eq!(
        achados.first().map(|original| original.format),
        Some(Format::Svg)
    );
}
