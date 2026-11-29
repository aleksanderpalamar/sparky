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
    let loja = SortFile::new(arquivo.clone());
    for entrada in memoria.entries() {
        assert!(
            loja.remember(&entrada.folder, entrada.key, entrada.direction)
                .is_ok()
        );
    }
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

#[test]
fn duas_janelas_nao_apagam_a_ordem_uma_da_outra() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("sparky/files-sort");
    let primeira = SortFile::new(arquivo.clone());
    let segunda = SortFile::new(arquivo.clone());
    assert!(
        primeira
            .remember(Path::new("/a"), SortKey::Size, SortDirection::Ascending)
            .is_ok()
    );
    let vista = segunda.remember(Path::new("/b"), SortKey::Type, SortDirection::Ascending);
    let lida = SortFile::new(arquivo).load().unwrap_or_default();
    assert_eq!(vista, Ok(lida.clone()));
    assert_eq!(
        lida.recall(Path::new("/a")),
        Some((SortKey::Size, SortDirection::Ascending))
    );
    assert_eq!(
        lida.recall(Path::new("/b")),
        Some((SortKey::Type, SortDirection::Ascending))
    );
}

#[test]
fn gravacoes_ao_mesmo_tempo_guardam_todas_as_pastas() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let arquivo = dir.path().join("sparky/files-sort");
    let gravar = |prefixo: &'static str| {
        let arquivo = arquivo.clone();
        std::thread::spawn(move || {
            let loja = SortFile::new(arquivo);
            (0..30).all(|numero| {
                let pasta = PathBuf::from(format!("/{prefixo}{numero}"));
                loja.remember(&pasta, SortKey::Size, SortDirection::Ascending)
                    .is_ok()
            })
        })
    };
    let (um, dois) = (gravar("x"), gravar("y"));
    assert!(um.join().unwrap_or(false) && dois.join().unwrap_or(false));
    let lida = SortFile::new(arquivo).load().unwrap_or_default();
    assert_eq!(lida.entries().len(), 60);
}
