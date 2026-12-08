use std::fs;
use std::path::Path;

use super::folder::FolderShelf;
use super::install::Shelf;

#[test]
fn grava_criando_as_pastas_que_faltam() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporária");
    };
    let shelf = FolderShelf::new(dir.path().join("Sparky"));
    assert!(
        shelf
            .put(Path::new("scalable/places/folder.svg"), "<svg/>")
            .is_ok()
    );
    let lido = fs::read_to_string(dir.path().join("Sparky/scalable/places/folder.svg"));
    assert_eq!(lido.ok().as_deref(), Some("<svg/>"));
}

#[test]
fn gravar_de_novo_substitui_o_conteudo() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporária");
    };
    let shelf = FolderShelf::new(dir.path().to_path_buf());
    assert!(shelf.put(Path::new("index.theme"), "antigo").is_ok());
    assert!(shelf.put(Path::new("index.theme"), "novo").is_ok());
    let lido = fs::read_to_string(dir.path().join("index.theme"));
    assert_eq!(lido.ok().as_deref(), Some("novo"));
    let sobras = fs::read_dir(dir.path())
        .map(|itens| itens.count())
        .unwrap_or(0);
    assert_eq!(sobras, 1);
}
