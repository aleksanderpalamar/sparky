use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::app_launch::AppLauncher;

const ARQUIVO: &str = "/tmp/placa mae.stl";

fn preparado(conteudo: &str) -> (tempfile::TempDir, AppLauncher) {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporária")
    };
    assert!(fs::write(dir.path().join("app.desktop"), conteudo).is_ok());
    let terminal = vec!["sparky-terminal".to_owned()];
    let launcher = AppLauncher::new(vec![dir.path().to_path_buf()], terminal);
    (dir, launcher)
}

fn comando(conteudo: &str) -> Option<Vec<OsString>> {
    let (_dir, launcher) = preparado(conteudo);
    launcher.command("app.desktop", Path::new(ARQUIVO)).ok()
}

fn textos(lista: &[&str]) -> Option<Vec<OsString>> {
    Some(lista.iter().map(OsString::from).collect())
}

#[test]
fn app_grafico_abre_direto() {
    let freecad =
        "[Desktop Entry]\nType=Application\nName=FreeCAD\nExec=FreeCAD --single-instance %F\n";
    assert_eq!(
        comando(freecad),
        textos(&["FreeCAD", "--single-instance", ARQUIVO])
    );
}

#[test]
fn app_de_terminal_abre_no_terminal_da_sessao() {
    let vim = "[Desktop Entry]\nType=Application\nName=Vim\nExec=vim %F\nTerminal=true\n";
    assert_eq!(
        comando(vim),
        textos(&["sparky-terminal", "-e", "vim", ARQUIVO])
    );
}

#[test]
fn app_que_nao_existe_mais_ou_sem_comando_da_erro() {
    let sem_comando = "[Desktop Entry]\nType=Application\nName=Nada\n";
    assert_eq!(comando(sem_comando), None);
    let (_dir, launcher) = preparado(sem_comando);
    let erro = launcher
        .command("removido.desktop", Path::new(ARQUIVO))
        .err()
        .map(|erro| erro.kind());
    assert_eq!(erro, Some(ErrorKind::NotFound));
}
