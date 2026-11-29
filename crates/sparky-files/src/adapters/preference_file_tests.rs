use std::fs;

use super::preference_file::{PreferenceFile, Section};
use crate::domain::grid::ViewMode;
use crate::domain::order::Folders;
use crate::domain::preferences::Change;
use crate::domain::preferences::{Click, Preferences};
use crate::domain::zoom::Zooms;
use crate::ports::PreferenceStore;

trait Grava {
    fn grava(&self, preferences: Preferences) -> Result<(), String>;
}

impl Grava for PreferenceFile {
    fn grava(&self, preferences: Preferences) -> Result<(), String> {
        let changes = [
            Change::Folders(preferences.folders),
            Change::Click(preferences.click),
            Change::Zoom(ViewMode::Grid, preferences.zooms.grid),
            Change::Zoom(ViewMode::List, preferences.zooms.list),
            Change::Typing(preferences.typing),
            Change::Recents(preferences.recents),
        ];
        changes
            .into_iter()
            .try_for_each(|change| self.change(change).map(drop))
    }
}

fn mudadas() -> Preferences {
    Preferences {
        folders: Folders::Mixed,
        click: Click::Single,
        zooms: Zooms {
            grid: 150,
            list: 75,
        },
        typing: crate::domain::typing::Typing::Path,
        recents: crate::domain::preferences::Recents::Hidden,
    }
}

#[test]
fn sem_arquivo_carrega_o_padrao() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let loja = PreferenceFile::new(dir.path().join("sparky/files.toml"), Section::Manager);
    assert_eq!(loja.load(), Ok(Preferences::default()));
}

#[test]
fn gravar_e_abrir_de_novo_devolve_as_mesmas_preferencias() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("sparky/files.toml");
    let gravada = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert_eq!(gravada.grava(mudadas()), Ok(()));
    let reaberta = PreferenceFile::new(arquivo, Section::Manager);
    assert_eq!(reaberta.load(), Ok(mudadas()));
}

#[test]
fn seletor_grava_na_propria_secao_sem_mexer_no_gerenciador() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    let seletor = PreferenceFile::new(arquivo.clone(), Section::Chooser);
    assert_eq!(seletor.grava(mudadas()), Ok(()));
    let gerenciador = PreferenceFile::new(arquivo, Section::Manager);
    assert_eq!(gerenciador.load(), Ok(Preferences::default()));
    assert_eq!(seletor.load(), Ok(mudadas()));
}

#[test]
fn gravar_preserva_o_resto_do_config() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    let original = "# minhas preferencias\n[file_chooser]\nsingle_click = true\n";
    assert!(fs::write(&arquivo, original).is_ok());
    let loja = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert_eq!(loja.grava(mudadas()), Ok(()));
    let texto = fs::read_to_string(&arquivo).unwrap_or_default();
    assert!(texto.starts_with(original));
    assert!(
        sparky_config::parse_files(&texto).is_ok_and(|config| config.file_chooser.single_click)
    );
}

#[test]
fn zoom_fora_da_faixa_no_arquivo_e_limitado() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    assert!(fs::write(&arquivo, "[files]\nzoom_grid = 9000\nzoom_list = 1\n").is_ok());
    let loja = PreferenceFile::new(arquivo, Section::Manager);
    let zooms = loja.load().map(|preferences| preferences.zooms);
    assert_eq!(
        zooms,
        Ok(Zooms {
            grid: 500,
            list: 50
        })
    );
}

#[test]
fn config_invalido_devolve_erro_e_nao_e_sobrescrito() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    assert!(fs::write(&arquivo, "[files\n").is_ok());
    let loja = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert!(loja.load().is_err());
    assert!(loja.grava(mudadas()).is_err());
    assert_eq!(fs::read_to_string(&arquivo).unwrap_or_default(), "[files\n");
}

#[test]
fn tipo_invalido_no_arquivo_nao_e_sobrescrito() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    let invalido = "[files]\nsingle_click = \"yes\"\n";
    assert!(fs::write(&arquivo, invalido).is_ok());
    let loja = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert!(loja.load().is_err());
    assert!(loja.grava(mudadas()).is_err());
    assert_eq!(fs::read_to_string(&arquivo).unwrap_or_default(), invalido);
}

#[test]
fn gravacoes_ao_mesmo_tempo_nao_perdem_a_secao_da_outra() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("sparky/files.toml");
    let gravar = |section: Section, grid: u16| {
        let arquivo = arquivo.clone();
        std::thread::spawn(move || {
            let loja = PreferenceFile::new(arquivo, section);
            (0..40).all(|_| {
                let mut preferencias = mudadas();
                preferencias.zooms.grid = grid;
                loja.grava(preferencias).is_ok()
            })
        })
    };
    let gerenciador = gravar(Section::Manager, 150);
    let seletor = gravar(Section::Chooser, 200);
    assert!(gerenciador.join().unwrap_or(false));
    assert!(seletor.join().unwrap_or(false));
    let grade = |section| {
        PreferenceFile::new(arquivo.clone(), section)
            .load()
            .map(|p| p.zooms.grid)
    };
    assert_eq!(grade(Section::Manager), Ok(150));
    assert_eq!(grade(Section::Chooser), Ok(200));
}

#[test]
fn janela_com_copia_antiga_so_grava_o_que_mudou() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files.toml");
    let primeira = PreferenceFile::new(arquivo.clone(), Section::Manager);
    let segunda = PreferenceFile::new(arquivo.clone(), Section::Manager);
    assert!(primeira.change(Change::Click(Click::Single)).is_ok());
    let vista = segunda.change(Change::Zoom(ViewMode::Grid, 150));
    assert_eq!(
        vista.as_ref().map(|p| (p.click, p.zooms.grid)),
        Ok((Click::Single, 150))
    );
    assert_eq!(PreferenceFile::new(arquivo, Section::Manager).load(), vista);
}
