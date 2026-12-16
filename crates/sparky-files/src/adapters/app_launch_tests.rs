use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::app_launch::{AppLauncher, Launch};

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
    palavras(&launcher)
}

fn palavras(launcher: &AppLauncher) -> Option<Vec<OsString>> {
    match launcher.plan("app.desktop", Path::new(ARQUIVO)) {
        Ok(Launch::Command { words, .. }) => Some(words),
        _ => None,
    }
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
        .plan("removido.desktop", Path::new(ARQUIVO))
        .err()
        .map(|erro| erro.kind());
    assert_eq!(erro, Some(ErrorKind::NotFound));
}

#[test]
fn campos_da_entrada_acompanham_as_suas_opcoes() {
    let (dir, launcher) = preparado(
        "[Desktop Entry]\nType=Application\nName=Meu Visor\nIcon=visor\nExec=visor --caption %c %i --from %k %U\n",
    );
    let local = dir.path().join("app.desktop");
    assert_eq!(
        palavras(&launcher),
        textos(&[
            "visor",
            "--caption",
            "Meu Visor",
            "--icon",
            "visor",
            "--from",
            &local.to_string_lossy(),
            "file:///tmp/placa%20mae.stl",
        ])
    );
}

#[test]
fn app_comeca_na_pasta_pedida_pela_entrada() {
    let Ok(pasta) = tempfile::tempdir().and_then(|dir| dir.path().canonicalize().map(|p| (dir, p)))
    else {
        panic!("sem pasta temporária")
    };
    let (_guarda, pasta) = pasta;
    let saida = pasta.join("saida");
    let (_dir, launcher) = preparado(&format!(
        "[Desktop Entry]\nType=Application\nName=App\nPath={}\nExec=sh -c \"pwd > {}\" sh %f\n",
        pasta.display(),
        saida.display()
    ));
    assert!(launcher.launch("app.desktop", Path::new(ARQUIVO)).is_ok());
    let lido = (0..500).find_map(|_| {
        std::thread::sleep(std::time::Duration::from_millis(10));
        fs::read_to_string(&saida)
            .ok()
            .filter(|texto| texto.ends_with('\n'))
    });
    assert_eq!(lido, Some(format!("{}\n", pasta.display())));
}

#[test]
fn app_so_de_dbus_e_ativado_e_entra_na_lista() {
    let (_dir, launcher) =
        preparado("[Desktop Entry]\nType=Application\nName=App\nDBusActivatable=true\n");
    assert_eq!(
        launcher.plan("app.desktop", Path::new(ARQUIVO)).ok(),
        Some(Launch::Activation)
    );
    assert!(launcher.activatable().contains("app.desktop"));
}

#[test]
fn app_de_dbus_com_comando_usa_o_comando() {
    let completo =
        "[Desktop Entry]\nType=Application\nName=App\nExec=visor %f\nDBusActivatable=true\n";
    assert_eq!(comando(completo), textos(&["visor", ARQUIVO]));
    let (_dir, launcher) = preparado(completo);
    assert!(launcher.activatable().is_empty());
}
