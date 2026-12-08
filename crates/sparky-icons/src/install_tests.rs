use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use sparky_theme::{Palette, TerminalPalette};

use super::catalog::{Context, Icon};
use super::install::{Shelf, install, install_artwork, share_apps};
use super::paint::Paint;
use super::raster_art::SIZES;
use super::third_party::{Format, Original};

#[derive(Default)]
struct Prateleira {
    gravados: RefCell<Vec<(PathBuf, String)>>,
    removidos: RefCell<Vec<PathBuf>>,
}

impl Shelf for Prateleira {
    fn put(&self, relative: &Path, contents: &str) -> io::Result<()> {
        self.put_bytes(relative, contents.as_bytes())
    }

    fn put_bytes(&self, relative: &Path, contents: &[u8]) -> io::Result<()> {
        self.gravados.borrow_mut().push((
            relative.to_path_buf(),
            String::from_utf8_lossy(contents).into_owned(),
        ));
        Ok(())
    }

    fn remove(&self, relative: &Path) -> io::Result<()> {
        self.removidos.borrow_mut().push(relative.to_path_buf());
        Ok(())
    }
}

struct Quebrada;

impl Shelf for Quebrada {
    fn put(&self, _: &Path, _: &str) -> io::Result<()> {
        Err(io::Error::other("disco cheio"))
    }

    fn put_bytes(&self, _: &Path, _: &[u8]) -> io::Result<()> {
        Err(io::Error::other("disco cheio"))
    }

    fn remove(&self, _: &Path) -> io::Result<()> {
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

fn original(format: Format, bytes: Vec<u8>) -> Original {
    Original {
        name: "firefox".to_owned(),
        format,
        bytes,
    }
}

#[test]
fn original_vetorial_grava_o_svg_e_apaga_os_png_antigos() {
    let prateleira = Prateleira::default();
    let svg = original(Format::Svg, b"<svg/>".to_vec());
    assert!(install_artwork(&prateleira, &paint(), &[svg]).is_ok());
    let gravados = prateleira.gravados.borrow();
    assert_eq!(gravados.len(), 1);
    assert_eq!(gravados[0].0, Path::new("scalable/apps/firefox.svg"));
    let removidos = prateleira.removidos.borrow();
    assert_eq!(removidos.len(), SIZES.len());
    assert!(removidos.contains(&PathBuf::from("48x48/apps/firefox.png")));
}

#[test]
fn original_em_png_grava_os_tamanhos_e_apaga_o_svg_antigo() {
    let imagem = image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    assert!(imagem.write_to(&mut bytes, image::ImageFormat::Png).is_ok());
    let prateleira = Prateleira::default();
    let png = original(Format::Png, bytes.into_inner());
    assert!(install_artwork(&prateleira, &paint(), &[png]).is_ok());
    let caminhos: Vec<PathBuf> = prateleira
        .gravados
        .borrow()
        .iter()
        .map(|(caminho, _)| caminho.clone())
        .collect();
    let esperados: Vec<PathBuf> = SIZES
        .iter()
        .map(|tamanho| PathBuf::from(format!("{tamanho}x{tamanho}/apps/firefox.png")))
        .collect();
    assert_eq!(caminhos, esperados);
    assert_eq!(
        *prateleira.removidos.borrow(),
        vec![PathBuf::from("scalable/apps/firefox.svg")]
    );
}

#[test]
fn original_ilegivel_nao_grava_nem_apaga() {
    let prateleira = Prateleira::default();
    let quebrado = original(Format::Png, vec![1, 2, 3]);
    assert!(install_artwork(&prateleira, &paint(), &[quebrado]).is_ok());
    assert!(prateleira.gravados.borrow().is_empty());
    assert!(prateleira.removidos.borrow().is_empty());
}
