use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use rustix::fs::{CWD, FileType, Mode, mknodat};
use tempfile::TempDir;

use crate::adapters::checksum::Sha256Hasher;
use crate::adapters::home_trash::HomeTrash;
use crate::adapters::local_disk::LocalDisk;
use crate::domain::properties::Checksum;
use crate::ports::{Disk, Hasher};

fn fila(dir: &TempDir) -> PathBuf {
    let caminho = dir.path().join("fila");
    let criada = mknodat(CWD, &caminho, FileType::Fifo, Mode::RUSR | Mode::WUSR, 0);
    assert!(criada.is_ok());
    caminho
}

fn pasta() -> TempDir {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    dir
}

fn disco(raiz: &Path) -> LocalDisk {
    LocalDisk::new(HomeTrash::new(raiz.join("Trash")))
}

#[test]
fn fila_nomeada_nao_oferece_sha256() {
    let dir = pasta();
    let caminho = fila(&dir);
    let propriedades = disco(dir.path()).properties(&caminho);
    assert_eq!(
        propriedades.map(|item| item.checksum).ok(),
        Some(Checksum::None)
    );
}

#[test]
fn sha256_recusa_fila_nomeada_sem_travar() {
    let dir = pasta();
    let caminho = fila(&dir);
    assert!(
        Sha256Hasher
            .sha256(&caminho, &AtomicBool::new(false))
            .is_err()
    );
}
