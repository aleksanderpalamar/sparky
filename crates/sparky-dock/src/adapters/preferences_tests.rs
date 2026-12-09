use std::fs;

use sparky_config::{Config, Dock};

use super::preferences::{Watched, read, watched};

#[test]
fn sem_arquivo_vale_o_padrao_e_com_secao_vale_o_arquivo() {
    let Ok(home) = tempfile::tempdir() else {
        panic!("sem diretório temporário");
    };
    let path = home.path().join("sparky.toml");
    assert_eq!(read(&path).map(|config| config.dock), Ok(Dock::default()));
    assert!(fs::write(&path, "[dock]\nsize = 48\nautohide = true\n").is_ok());
    assert_eq!(
        read(&path).map(|config| (config.dock.size, config.dock.autohide)),
        Ok((48, true))
    );
}

#[test]
fn arquivo_invalido_vira_erro_sem_derrubar_o_dock() {
    let Ok(home) = tempfile::tempdir() else {
        panic!("sem diretório temporário");
    };
    let path = home.path().join("sparky.toml");
    assert!(fs::write(&path, "[dock]\nmagnify = true\n").is_ok());
    assert!(read(&path).is_err());
}

#[test]
fn cada_leitura_entrega_a_dock_e_o_comando_do_lancador() {
    let mut config = Config::default();
    config.apps.launcher = "rofi -show drun".to_owned();
    assert_eq!(
        watched(config),
        [
            Watched::Dock(Dock::default()),
            Watched::Launcher("rofi -show drun".to_owned())
        ]
    );
}
