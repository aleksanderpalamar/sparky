use std::path::{Path, PathBuf};

use super::order::{SortDirection, SortKey};
use super::sort_memory::{LIMIT, SortMemory};

#[test]
fn lembra_a_ordem_de_cada_pasta() {
    let mut memoria = SortMemory::default();
    memoria.remember(
        PathBuf::from("/a"),
        SortKey::Size,
        SortDirection::Descending,
    );
    memoria.remember(
        PathBuf::from("/b"),
        SortKey::Modified,
        SortDirection::Ascending,
    );
    assert_eq!(
        memoria.recall(Path::new("/a")),
        Some((SortKey::Size, SortDirection::Descending))
    );
    assert_eq!(
        memoria.recall(Path::new("/b")),
        Some((SortKey::Modified, SortDirection::Ascending))
    );
    assert_eq!(memoria.recall(Path::new("/c")), None);
}

#[test]
fn voltar_ao_padrao_esquece_a_pasta() {
    let mut memoria = SortMemory::default();
    memoria.remember(PathBuf::from("/a"), SortKey::Size, SortDirection::Ascending);
    memoria.remember(PathBuf::from("/a"), SortKey::Name, SortDirection::Ascending);
    assert_eq!(memoria.recall(Path::new("/a")), None);
    assert!(memoria.entries().is_empty());
}

#[test]
fn passando_do_limite_esquece_as_mais_antigas() {
    let mut memoria = SortMemory::default();
    for numero in 0..=LIMIT {
        memoria.remember(
            PathBuf::from(format!("/p{numero}")),
            SortKey::Size,
            SortDirection::Ascending,
        );
    }
    memoria.remember(
        PathBuf::from("/p1"),
        SortKey::Type,
        SortDirection::Ascending,
    );
    memoria.remember(
        PathBuf::from("/nova"),
        SortKey::Size,
        SortDirection::Ascending,
    );
    assert_eq!(memoria.entries().len(), LIMIT);
    assert_eq!(memoria.recall(Path::new("/p0")), None);
    assert_eq!(memoria.recall(Path::new("/p2")), None);
    assert!(memoria.recall(Path::new("/p1")).is_some());
    assert!(memoria.recall(Path::new("/nova")).is_some());
}
