use std::fs;

use sparky_icons::location::targets;

use sparky_icons::third_party_mode::ThirdParty;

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
    store.apply(&theme, ThirdParty::Tinted)?;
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
    assert!(store.apply(&theme, ThirdParty::Tinted).is_err());
    assert!(!cores.exists());
    Ok(())
}

#[test]
fn refazer_os_icones_usa_as_cores_gravadas() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let icons = targets(dir.path().to_str(), "/sem-uso");
    let cores = dir.path().join("cfg/colors.toml");
    fs::create_dir_all(dir.path().join("cfg"))?;
    fs::write(&cores, "accent = \"#0a0b0c\"\n")?;
    let store = ThemeFiles::new(Vec::new(), cores, dir.path().join("padrao/colors.toml"))
        .with_icons(icons.clone());
    store.repaint_icons(ThirdParty::Original)?;
    let app = fs::read_to_string(icons.hicolor.join("scalable/apps/sparky-files.svg"))?;
    assert!(app.contains("#0a0b0c"));
    Ok(())
}
