use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::AtomicBool;

use super::measure::DiskMeasure;
use crate::domain::properties::Contents;
use crate::ports::Measurer;

fn sem_cancelar() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn conta_tudo_dentro_da_pasta_e_soma_os_arquivos() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let raiz = dir.path().join("raiz");
    assert!(fs::create_dir_all(raiz.join("sub")).is_ok());
    assert!(fs::write(raiz.join("a.txt"), "123").is_ok());
    assert!(fs::write(raiz.join("sub/b.txt"), "12345").is_ok());
    let contado = DiskMeasure.measure(&[raiz], &sem_cancelar());
    assert_eq!(
        contado,
        Contents::Counted {
            items: 3,
            bytes: 8,
            partial: false
        }
    );
}

#[test]
fn varios_itens_contam_tambem_os_escolhidos() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let pasta = dir.path().join("pasta");
    let arquivo = dir.path().join("solto.txt");
    assert!(fs::create_dir(&pasta).is_ok());
    assert!(fs::write(pasta.join("dentro.txt"), "12").is_ok());
    assert!(fs::write(&arquivo, "1234").is_ok());
    let contado = DiskMeasure.measure(&[pasta, arquivo], &sem_cancelar());
    assert_eq!(
        contado,
        Contents::Counted {
            items: 3,
            bytes: 6,
            partial: false
        }
    );
}

#[test]
fn pasta_sem_acesso_e_negada_e_subpasta_sem_acesso_deixa_parcial() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let fechada = dir.path().join("fechada");
    let aberta = dir.path().join("aberta");
    assert!(fs::create_dir(&fechada).is_ok());
    assert!(fs::create_dir_all(aberta.join("trancada")).is_ok());
    assert!(fs::write(aberta.join("x.txt"), "1").is_ok());
    let trancar = |caminho: &std::path::Path, modo| {
        fs::set_permissions(caminho, fs::Permissions::from_mode(modo))
    };
    assert!(trancar(&fechada, 0o000).is_ok());
    assert!(trancar(&aberta.join("trancada"), 0o000).is_ok());
    if fs::read_dir(&fechada).is_ok() {
        assert!(trancar(&fechada, 0o755).is_ok());
        assert!(trancar(&aberta.join("trancada"), 0o755).is_ok());
        return;
    }
    let negada = DiskMeasure.measure(std::slice::from_ref(&fechada), &sem_cancelar());
    let parcial = DiskMeasure.measure(std::slice::from_ref(&aberta), &sem_cancelar());
    assert!(trancar(&fechada, 0o755).is_ok());
    assert!(trancar(&aberta.join("trancada"), 0o755).is_ok());
    assert_eq!(negada, Contents::Denied);
    assert_eq!(
        parcial,
        Contents::Counted {
            items: 2,
            bytes: 1,
            partial: true
        }
    );
}

#[test]
fn cancelado_para_logo() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    assert!(fs::write(dir.path().join("a"), "1").is_ok());
    let contado = DiskMeasure.measure(&[dir.path().to_path_buf()], &AtomicBool::new(true));
    assert_eq!(contado, Contents::Counting);
}

#[test]
fn link_escolhido_para_pasta_conta_o_destino_sem_seguir_links_internos() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let alvo = dir.path().join("alvo");
    assert!(fs::create_dir(&alvo).is_ok());
    assert!(fs::write(alvo.join("a.txt"), "1234").is_ok());
    assert!(std::os::unix::fs::symlink(&alvo, alvo.join("volta")).is_ok());
    let link = dir.path().join("atalho");
    assert!(std::os::unix::fs::symlink(&alvo, &link).is_ok());
    let contado = DiskMeasure.measure(&[link], &sem_cancelar());
    let Contents::Counted { items, partial, .. } = contado else {
        panic!("contagem nao terminou: {contado:?}")
    };
    assert_eq!((items, partial), (2, false));
}
