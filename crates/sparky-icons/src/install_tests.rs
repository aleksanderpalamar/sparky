use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use sparky_theme::{Palette, TerminalPalette};

use super::catalog::{Context, Icon};
use super::install::{Shelf, install, share_apps};
use super::paint::Paint;

#[derive(Default)]
struct Prateleira {
    gravados: RefCell<Vec<(PathBuf, String)>>,
}

impl Shelf for Prateleira {
    fn put(&self, relative: &Path, contents: &str) -> io::Result<()> {
        self.gravados
            .borrow_mut()
            .push((relative.to_path_buf(), contents.to_owned()));
        Ok(())
    }
}

struct Quebrada;

impl Shelf for Quebrada {
    fn put(&self, _: &Path, _: &str) -> io::Result<()> {
        Err(io::Error::other("disco cheio"))
    }
}

const PASTA: Icon = Icon {
    name: "folder",
    context: Context::Places,
    template: r#"<svg><rect fill="@accent@"/></svg>"#,
};

fn paint() -> Paint {
    Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY)
}

#[test]
fn grava_o_indice_e_cada_icone_com_as_cores_do_tema() {
    let prateleira = Prateleira::default();
    assert!(install(&prateleira, &paint(), &[PASTA]).is_ok());
    let gravados = prateleira.gravados.borrow();
    assert_eq!(gravados[0].0, Path::new("index.theme"));
    assert_eq!(gravados[1].0, Path::new("scalable/places/folder.svg"));
    assert_eq!(gravados[1].1, r##"<svg><rect fill="#e95420"/></svg>"##);
}

#[test]
fn sem_icones_grava_so_o_indice() {
    let prateleira = Prateleira::default();
    assert!(install(&prateleira, &paint(), &[]).is_ok());
    assert_eq!(prateleira.gravados.borrow().len(), 1);
}

#[test]
fn a_falha_ao_gravar_chega_a_quem_chamou() {
    let erro = install(&Quebrada, &paint(), &[PASTA]).err();
    assert_eq!(
        erro.map(|erro| erro.to_string()).as_deref(),
        Some("disco cheio")
    );
}

const TERMINAL: Icon = Icon {
    name: "sparky-terminal",
    context: Context::Apps,
    template: r#"<svg fill="@accent@"/>"#,
};

#[test]
fn so_os_icones_de_app_vao_para_o_hicolor_e_sem_indice() {
    let prateleira = Prateleira::default();
    assert!(share_apps(&prateleira, &paint(), &[PASTA, TERMINAL]).is_ok());
    let gravados = prateleira.gravados.borrow();
    assert_eq!(gravados.len(), 1);
    assert_eq!(
        gravados[0].0,
        Path::new("scalable/apps/sparky-terminal.svg")
    );
    assert_eq!(gravados[0].1, r##"<svg fill="#e95420"/>"##);
}

#[test]
fn os_originais_recoloridos_vao_para_a_pasta_de_apps_do_tema() {
    let prateleira = Prateleira::default();
    let original = super::third_party::Original {
        name: "firefox".to_owned(),
        format: super::third_party::Format::Png,
        bytes: vec![1, 2, 3],
    };
    assert!(super::install::install_artwork(&prateleira, &paint(), &[original]).is_ok());
    let gravados = prateleira.gravados.borrow();
    assert_eq!(gravados.len(), 1);
    assert_eq!(gravados[0].0, Path::new("scalable/apps/firefox.svg"));
    assert!(gravados[0].1.contains("base64,AQID"));
}
