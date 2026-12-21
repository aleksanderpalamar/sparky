use std::fs;
use std::os::unix::fs::PermissionsExt;

use super::executable::make_executable;

fn modo(caminho: &std::path::Path) -> u32 {
    fs::metadata(caminho).map_or(0, |dados| dados.permissions().mode() & 0o777)
}

#[test]
fn da_permissao_de_execucao_a_quem_pode_ler() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let arquivo = pasta.path().join("Tool.AppImage");
    assert!(fs::write(&arquivo, "elf").is_ok());
    assert!(fs::set_permissions(&arquivo, fs::Permissions::from_mode(0o640)).is_ok());
    assert!(make_executable(&arquivo).is_ok());
    assert_eq!(modo(&arquivo), 0o750);
}

#[test]
fn arquivo_ja_executavel_fica_como_esta() {
    let pasta = tempfile::tempdir().expect("pasta temporária");
    let arquivo = pasta.path().join("Tool.AppImage");
    assert!(fs::write(&arquivo, "elf").is_ok());
    assert!(fs::set_permissions(&arquivo, fs::Permissions::from_mode(0o700)).is_ok());
    assert!(make_executable(&arquivo).is_ok());
    assert_eq!(modo(&arquivo), 0o700);
}
