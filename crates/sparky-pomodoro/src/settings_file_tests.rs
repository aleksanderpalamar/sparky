use std::fs;

use crate::settings::Settings;
use crate::settings_file::SettingsFile;
use crate::store::SettingsStore;

#[test]
fn sem_arquivo_nao_ha_configuracao_salva() {
    let pasta = tempfile::tempdir().unwrap_or_else(|error| panic!("{error}"));
    let arquivo = SettingsFile::new(pasta.path());
    assert_eq!(arquivo.load(), Ok(None));
}

#[test]
fn salvar_e_ler_devolve_as_mesmas_configuracoes() {
    let pasta = tempfile::tempdir().unwrap_or_else(|error| panic!("{error}"));
    let arquivo = SettingsFile::new(pasta.path());
    let settings = Settings {
        focus: 50,
        short_break: 10,
        long_break: 30,
        cycles: 3,
        auto_breaks: true,
        sound: false,
    };
    assert_eq!(arquivo.save(&settings), Ok(()));
    assert_eq!(arquivo.load(), Ok(Some(settings)));
    assert!(pasta.path().join("sparky/pomodoro.json").exists());
}

#[test]
fn campos_ausentes_ficam_com_o_padrao_e_os_demais_dentro_dos_limites() {
    let pasta = tempfile::tempdir().unwrap_or_else(|error| panic!("{error}"));
    fs::create_dir_all(pasta.path().join("sparky")).unwrap_or_else(|error| panic!("{error}"));
    fs::write(
        pasta.path().join("sparky/pomodoro.json"),
        r#"{"focus":500}"#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let lido = SettingsFile::new(pasta.path()).load();
    assert_eq!(
        lido,
        Ok(Some(Settings {
            focus: 120,
            ..Settings::default()
        }))
    );
}

#[test]
fn arquivo_corrompido_vira_erro() {
    let pasta = tempfile::tempdir().unwrap_or_else(|error| panic!("{error}"));
    fs::create_dir_all(pasta.path().join("sparky")).unwrap_or_else(|error| panic!("{error}"));
    fs::write(pasta.path().join("sparky/pomodoro.json"), "{")
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(SettingsFile::new(pasta.path()).load().is_err());
}
