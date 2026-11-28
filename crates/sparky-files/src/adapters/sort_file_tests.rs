use std::fs;
use std::path::{Path, PathBuf};

use super::sort_file::SortFile;
use crate::domain::order::{SortDirection, SortKey};
use crate::domain::sort_memory::SortMemory;
use crate::ports::SortStore;

#[test]
fn sem_arquivo_nao_ha_ordem_lembrada() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let loja = SortFile::new(dir.path().join("sparky/files-sort"));
    assert_eq!(loja.load(), Ok(SortMemory::default()));
}

#[test]
fn gravar_e_ler_de_novo_mantem_pastas_com_espaco_e_acento() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let mut memoria = SortMemory::default();
    memoria.remember(
        PathBuf::from("/home/ana/Músicas antigas"),
        SortKey::Size,
        SortDirection::Descending,
    );
    memoria.remember(
        PathBuf::from("/tmp/x"),
        SortKey::Type,
        SortDirection::Ascending,
    );
    let arquivo = dir.path().join("sparky/files-sort");
    assert_eq!(SortFile::new(arquivo.clone()).save(&memoria), Ok(()));
    assert_eq!(SortFile::new(arquivo).load(), Ok(memoria));
}

#[test]
fn linhas_estranhas_sao_ignoradas() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("files-sort");
    let texto = "lixo\nsize\tdesc\t/a\nnada\tasc\t/b\nmodified\tasc\t\n";
    assert!(fs::write(&arquivo, texto).is_ok());
    let memoria = SortFile::new(arquivo).load().unwrap_or_default();
    assert_eq!(memoria.entries().len(), 1);
    assert_eq!(
        memoria.recall(Path::new("/a")),
        Some((SortKey::Size, SortDirection::Descending))
    );
}
