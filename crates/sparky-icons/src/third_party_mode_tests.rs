use std::cell::RefCell;
use std::io;
use std::path::{Path, PathBuf};

use sparky_theme::{Palette, TerminalPalette};

use super::install::Shelf;
use super::paint::Paint;
use super::raster_art::SIZES;
use super::third_party::{Format, Original};
use super::third_party_mode::{ThirdParty, place_artwork};

#[derive(Default)]
struct Prateleira {
    gravados: RefCell<Vec<PathBuf>>,
    removidos: RefCell<Vec<PathBuf>>,
}

impl Shelf for Prateleira {
    fn put(&self, relative: &Path, _: &str) -> io::Result<()> {
        self.gravados.borrow_mut().push(relative.to_path_buf());
        Ok(())
    }

    fn put_bytes(&self, relative: &Path, _: &[u8]) -> io::Result<()> {
        self.gravados.borrow_mut().push(relative.to_path_buf());
        Ok(())
    }

    fn remove(&self, relative: &Path) -> io::Result<()> {
        self.removidos.borrow_mut().push(relative.to_path_buf());
        Ok(())
    }
}

fn paint() -> Paint {
    Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY)
}

fn firefox() -> Original {
    Original {
        name: "firefox".to_owned(),
        format: Format::Svg,
        bytes: b"<svg/>".to_vec(),
    }
}

#[test]
fn a_escolha_vem_do_interruptor_da_dock() {
    assert_eq!(ThirdParty::from_setting(true), ThirdParty::Tinted);
    assert_eq!(ThirdParty::from_setting(false), ThirdParty::Original);
}

#[test]
fn recoloridos_gravam_a_arte_no_tema() {
    let prateleira = Prateleira::default();
    let feito = place_artwork(&prateleira, &paint(), &[firefox()], ThirdParty::Tinted);
    assert!(feito.is_ok());
    assert_eq!(
        *prateleira.gravados.borrow(),
        vec![PathBuf::from("scalable/apps/firefox.svg")]
    );
}

#[test]
fn originais_apagam_toda_a_arte_gerada_e_nao_gravam_nada() {
    let prateleira = Prateleira::default();
    let feito = place_artwork(&prateleira, &paint(), &[firefox()], ThirdParty::Original);
    assert!(feito.is_ok());
    assert!(prateleira.gravados.borrow().is_empty());
    let removidos = prateleira.removidos.borrow();
    assert!(removidos.contains(&PathBuf::from("scalable/apps/firefox.svg")));
    for tamanho in SIZES {
        let png = PathBuf::from(format!("{tamanho}x{tamanho}/apps/firefox.png"));
        assert!(removidos.contains(&png), "{}", png.display());
    }
    assert_eq!(removidos.len(), SIZES.len() + 1);
}

#[test]
fn le_a_escolha_do_sparky_toml_e_recolore_sem_ele() {
    assert_eq!(ThirdParty::from_config(None), ThirdParty::Tinted);
    assert_eq!(ThirdParty::from_config(Some("")), ThirdParty::Tinted);
    assert_eq!(ThirdParty::from_config(Some("[dock\n")), ThirdParty::Tinted);
    assert_eq!(
        ThirdParty::from_config(Some("[dock]\ntinted_icons = false\n")),
        ThirdParty::Original
    );
}
