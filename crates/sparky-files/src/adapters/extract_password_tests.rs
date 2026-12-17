use std::fs;
use std::path::Path;
use std::process::Command;

use super::extract_tests::{nomes, pasta};
use crate::adapters::extract::extract;
use crate::adapters::passphrase::locked;
use crate::domain::archive::Extraction;
use crate::domain::transfer::Pace;

fn trancado(dir: &Path) -> std::path::PathBuf {
    trancado_com(dir, "segredo.txt")
}

fn trancado_com(dir: &Path, nome: &str) -> std::path::PathBuf {
    let origem = dir.join("origem");
    assert!(fs::create_dir(&origem).is_ok());
    assert!(fs::write(origem.join(nome), "oi").is_ok());
    let arquivo = dir.join("trancado.zip");
    let feito = Command::new("bsdtar")
        .args(["--format", "zip", "--options", "zip:encryption=zipcrypt"])
        .args(["--passphrase", "certa", "-cf"])
        .arg(&arquivo)
        .arg("-C")
        .arg(&origem)
        .arg(nome)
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
fn nome_parecido_com_erro_de_leitura_extrai_com_a_senha_certa() {
    for nome in [
        "relatorio: ZIP bad CRC: b.txt",
        "relatorio: ZIP decompression failed (1).txt",
        "relatorio: ZIP uncompressed data is b.txt",
        "relatorio: ZIP compressed data is wrong size (1).txt",
    ] {
        let dir = pasta();
        let arquivo = trancado_com(dir.path(), nome);
        let destino = dir.path().join("destino");
        assert!(fs::create_dir(&destino).is_ok());
        let certa = extract(&arquivo, &destino, Some("certa"), &mut |_| Pace::Go);
        assert_eq!(certa.ok(), Some(Extraction::Done(destino.join(nome))));
    }
}

#[test]
fn nome_parecido_com_senha_recusada_extrai_com_a_senha_certa() {
    for nome in [
        "relatorio: Incorrect passphrase.txt",
        "relatorio: Passphrase required for this entry.txt",
        "relatorio: Too many incorrect passphrases.txt",
        "relatório: Incorrect passphrase.txt",
    ] {
        let dir = pasta();
        let arquivo = trancado_com(dir.path(), nome);
        let destino = dir.path().join("destino");
        assert!(fs::create_dir(&destino).is_ok());
        let errada = extract(&arquivo, &destino, Some("errada"), &mut |_| Pace::Go);
        assert_eq!(errada.ok(), Some(Extraction::Locked));
        let certa = extract(&arquivo, &destino, Some("certa"), &mut |_| Pace::Go);
        assert_eq!(certa.ok(), Some(Extraction::Done(destino.join(nome))));
    }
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

#[test]
fn zip_sem_senha_com_passphrase_no_nome_extrai_normalmente() {
    let dir = pasta();
    let origem = dir.path().join("origem");
    assert!(fs::create_dir(&origem).is_ok());
    assert!(fs::write(origem.join("passphrase.txt"), "oi").is_ok());
    let arquivo = dir.path().join("aberto.zip");
    let feito = Command::new("bsdtar")
        .args(["--format", "zip", "-cf"])
        .arg(&arquivo)
        .arg("-C")
        .arg(&origem)
        .arg("passphrase.txt")
        .status();
    assert!(feito.is_ok_and(|status| status.success()));
    let destino = dir.path().join("destino");
    assert!(fs::create_dir(&destino).is_ok());
    let extraido = extract(&arquivo, &destino, None, &mut |_| Pace::Go);
    assert_eq!(
        extraido.ok(),
        Some(Extraction::Done(destino.join("passphrase.txt")))
    );
}

#[test]
fn so_as_mensagens_de_senha_do_libarchive_contam_como_trancado() {
    assert!(locked("x b.txt: Incorrect passphrase: Unknown error -1"));
    assert!(locked("bsdtar: Passphrase required for this entry"));
    assert!(!locked("x passphrase.txt"));
    assert!(!locked("x Incorrect passphrase.txt"));
}
