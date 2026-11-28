use std::fs;

use super::preference_file::{PreferenceFile, Section};
use crate::domain::order::Folders;
use crate::domain::preferences::{Click, Preferences};
use crate::domain::zoom::Zooms;
use crate::ports::PreferenceStore;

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
    assert_eq!(gravada.save(&mudadas()), Ok(()));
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
    assert_eq!(seletor.save(&mudadas()), Ok(()));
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
    assert_eq!(loja.save(&mudadas()), Ok(()));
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
    assert!(loja.save(&mudadas()).is_err());
    assert_eq!(fs::read_to_string(&arquivo).unwrap_or_default(), "[files\n");
}
