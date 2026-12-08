use std::fs;

use super::vector::Vectors;

#[test]
fn o_mesmo_arquivo_devolve_o_mesmo_identificador() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let caminho = dir.path().join("folder.svg");
    fs::write(&caminho, "<svg fill=\"#111111\"/>")?;
    let mut vetores = Vectors::default();
    assert_eq!(vetores.handle(&caminho).id(), vetores.handle(&caminho).id());
    Ok(())
}

#[test]
fn reescrever_o_arquivo_no_mesmo_caminho_gera_outro_identificador() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let caminho = dir.path().join("folder.svg");
    fs::write(&caminho, "<svg fill=\"#111111\"/>")?;
    let mut vetores = Vectors::default();
    let antes = vetores.handle(&caminho).id();
    let novo = dir.path().join("novo.svg");
    fs::write(&novo, "<svg fill=\"#222222\" class=\"outro\"/>")?;
    fs::rename(&novo, &caminho)?;
    assert_ne!(vetores.handle(&caminho).id(), antes);
    Ok(())
}

#[test]
fn arquivo_ausente_continua_apontando_para_o_caminho() {
    let caminho = std::path::Path::new("/caminho/que/nao/existe.svg");
    let mut vetores = Vectors::default();
    assert_eq!(
        vetores.handle(caminho).id(),
        iced::widget::svg::Handle::from_path(caminho).id()
    );
}
