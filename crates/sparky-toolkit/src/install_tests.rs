use std::fs;
use std::path::Path;

use sparky_theme::{Palette, Rgb};

use crate::install::{BACKUP, Targets, install};

fn alvos(raiz: &Path) -> Targets {
    Targets {
        gtk3: raiz.join("gtk-3.0"),
        gtk4: raiz.join("gtk-4.0"),
        qt: raiz.join("qt6ct"),
    }
}

fn ler(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn grava_o_css_nas_pastas_do_gtk_3_e_4() {
    let raiz = tempfile::tempdir().unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    for pasta in ["gtk-3.0", "gtk-4.0"] {
        let css = ler(&raiz.path().join(pasta).join("gtk.css"));
        assert!(
            css.contains("@define-color sparky_accent #e95420;"),
            "{pasta}"
        );
    }
}

#[test]
fn guarda_uma_copia_do_css_do_usuario_antes_de_trocar() {
    let raiz = tempfile::tempdir().unwrap();
    let pasta = raiz.path().join("gtk-3.0");
    fs::create_dir_all(&pasta).unwrap();
    fs::write(pasta.join("gtk.css"), "@import 'colors.css';\n").unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    assert_eq!(
        ler(&pasta.join(format!("gtk.css{BACKUP}"))),
        "@import 'colors.css';\n"
    );
}

#[test]
fn trocar_de_tema_de_novo_nao_apaga_a_copia_do_usuario() {
    let raiz = tempfile::tempdir().unwrap();
    let pasta = raiz.path().join("gtk-3.0");
    fs::create_dir_all(&pasta).unwrap();
    fs::write(pasta.join("gtk.css"), "meu css\n").unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    let outra = Palette {
        accent: Rgb::new(0xff, 0x6f, 0xae),
        ..Palette::SPARKY
    };
    install(&alvos(raiz.path()), &outra).unwrap();
    assert_eq!(ler(&pasta.join(format!("gtk.css{BACKUP}"))), "meu css\n");
    assert!(ler(&pasta.join("gtk.css")).contains("#ff6fae"));
}

#[test]
fn sem_css_do_usuario_nao_cria_copia() {
    let raiz = tempfile::tempdir().unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    assert!(
        !raiz
            .path()
            .join("gtk-3.0")
            .join(format!("gtk.css{BACKUP}"))
            .exists()
    );
}

#[test]
fn grava_o_esquema_o_estilo_e_a_configuracao_do_qt6ct() {
    let raiz = tempfile::tempdir().unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    let qt = raiz.path().join("qt6ct");
    let esquema = qt.join("colors/sparky.conf");
    let estilo = qt.join("qss/sparky.qss");
    assert!(ler(&esquema).starts_with("[ColorScheme]"));
    assert!(ler(&estilo).contains("QPushButton"));
    let conf = ler(&qt.join("qt6ct.conf"));
    assert!(conf.contains(&format!("color_scheme_path={}\n", esquema.display())));
    assert!(conf.contains(&format!("stylesheets={}\n", estilo.display())));
}

#[test]
fn guarda_uma_copia_da_configuracao_do_qt6ct_do_usuario() {
    let raiz = tempfile::tempdir().unwrap();
    let qt = raiz.path().join("qt6ct");
    fs::create_dir_all(&qt).unwrap();
    fs::write(qt.join("qt6ct.conf"), "[Appearance]\nstyle=kvantum\n").unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    install(&alvos(raiz.path()), &Palette::SPARKY).unwrap();
    assert_eq!(
        ler(&qt.join(format!("qt6ct.conf{BACKUP}"))),
        "[Appearance]\nstyle=kvantum\n"
    );
}
