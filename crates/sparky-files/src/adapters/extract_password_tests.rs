use std::fs;
use std::path::Path;
use std::process::Command;

use super::extract_tests::{nomes, pasta};
use crate::adapters::extract::extract;
use crate::domain::archive::Extraction;
use crate::domain::transfer::Pace;

fn trancado(dir: &Path) -> std::path::PathBuf {
    let origem = dir.join("origem");
    assert!(fs::create_dir(&origem).is_ok());
    assert!(fs::write(origem.join("segredo.txt"), "oi").is_ok());
    let arquivo = dir.join("trancado.zip");
    let feito = Command::new("bsdtar")
        .args(["--format", "zip", "--options", "zip:encryption=zipcrypt"])
        .args(["--passphrase", "certa", "-cf"])
        .arg(&arquivo)
        .arg("-C")
        .arg(&origem)
        .arg("segredo.txt")
        .status();
    assert!(feito.is_ok_and(|status| status.success()));
    arquivo
}

#[test]
fn zip_com_senha_pede_a_senha_e_recusa_a_errada_sem_deixar_restos() {
    let dir = pasta();
    let arquivo = trancado(dir.path());
    let destino = dir.path().join("destino");
    assert!(fs::create_dir(&destino).is_ok());
    let sem = extract(&arquivo, &destino, None, &mut |_| Pace::Go);
    assert_eq!(sem.ok(), Some(Extraction::Locked));
    let errada = extract(&arquivo, &destino, Some("errada"), &mut |_| Pace::Go);
    assert_eq!(errada.ok(), Some(Extraction::Locked));
    assert!(nomes(&destino).is_empty());
    let certa = extract(&arquivo, &destino, Some("certa"), &mut |_| Pace::Go);
    assert_eq!(
        certa.ok(),
        Some(Extraction::Done(destino.join("segredo.txt")))
    );
    assert_eq!(
        fs::read_to_string(destino.join("segredo.txt"))
            .ok()
            .as_deref(),
        Some("oi")
    );
}

#[test]
fn extrair_sobre_um_nome_existente_preserva_o_original() {
    let dir = pasta();
    let arquivo = trancado(dir.path());
    let destino = dir.path().join("destino");
    assert!(fs::create_dir(&destino).is_ok());
    assert!(fs::write(destino.join("segredo.txt"), "original").is_ok());
    let feito = extract(&arquivo, &destino, Some("certa"), &mut |_| Pace::Go);
    assert!(matches!(feito, Ok(Extraction::Done(_))));
    assert_eq!(
        fs::read_to_string(destino.join("segredo.txt"))
            .ok()
            .as_deref(),
        Some("original")
    );
    assert_eq!(nomes(&destino).len(), 2);
}
