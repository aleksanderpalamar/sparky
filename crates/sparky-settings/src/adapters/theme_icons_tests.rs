use std::fs;

use sparky_icons::location::targets;

use crate::adapters::theme_files::ThemeFiles;
use crate::domain::system::themes::Theme;
use crate::ports::themes::ThemeStore;

#[test]
fn aplicar_um_tema_gera_os_icones_com_as_cores_dele() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let icons = targets(dir.path().to_str(), "/sem-uso");
    let store = ThemeFiles::new(
        Vec::new(),
        dir.path().join("cfg/colors.toml"),
        dir.path().join("padrao/colors.toml"),
    )
    .with_icons(icons.clone());
    let theme = Theme::parse("azul", "accent = \"#010203\"\n").map_err(std::io::Error::other)?;
    store.apply(&theme)?;
    assert!(fs::read_to_string(icons.theme.join("index.theme"))?.contains("Name=Sparky"));
    let app = fs::read_to_string(icons.hicolor.join("scalable/apps/sparky-files.svg"))?;
    assert!(app.contains("#010203"));
    Ok(())
}

#[test]
fn os_icones_sao_gerados_antes_das_cores_mudarem() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let bloqueado = dir.path().join("arquivo");
    fs::write(&bloqueado, "preservado")?;
    let cores = dir.path().join("cfg/colors.toml");
    let store = ThemeFiles::new(
        Vec::new(),
        cores.clone(),
        dir.path().join("padrao/colors.toml"),
    )
    .with_icons(targets(bloqueado.to_str(), "/sem-uso"));
    let theme = Theme::parse("azul", "accent = \"#010203\"\n").map_err(std::io::Error::other)?;
    assert!(store.apply(&theme).is_err());
    assert!(!cores.exists());
    Ok(())
}
