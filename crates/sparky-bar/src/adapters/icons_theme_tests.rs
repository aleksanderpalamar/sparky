use std::fs;
use std::path::Path;

use super::Icons;
use crate::domain::tray::TrayIcon;

fn two_themes(root: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
    for name in ["Yaru", "Sparky"] {
        fs::create_dir_all(root.join(name).join("scalable/status")).unwrap();
        fs::write(
            root.join(name).join("index.theme"),
            "[Icon Theme]\nDirectories=scalable/status\n",
        )
        .unwrap();
    }
    let yaru = root.join("Yaru/scalable/status/audio-volume-high-symbolic.svg");
    let sparky = root.join("Sparky/scalable/status/audio-volume-high-symbolic.svg");
    fs::write(&yaru, "<svg/>").unwrap();
    fs::write(&sparky, "<svg/>").unwrap();
    (yaru, sparky)
}

fn switching(root: &Path) -> (Icons, std::sync::Arc<std::sync::Mutex<String>>) {
    let chosen = std::sync::Arc::new(std::sync::Mutex::new("Yaru".to_owned()));
    let reader = chosen.clone();
    let icons = Icons::watching(
        vec![root.to_owned()],
        Box::new(move || reader.lock().map(|name| name.clone()).unwrap_or_default()),
        std::time::Duration::ZERO,
    );
    (icons, chosen)
}

#[test]
fn trocar_o_tema_de_icones_muda_a_busca_sem_reiniciar_a_barra() {
    let root = tempfile::tempdir().unwrap();
    let (yaru, sparky) = two_themes(root.path());
    let (icons, chosen) = switching(root.path());
    assert_eq!(
        icons.resolve("audio-volume-high-symbolic", None),
        Some(TrayIcon::Symbolic(yaru))
    );
    *chosen.lock().unwrap() = "Sparky".to_owned();
    assert_eq!(icons.theme_name(), "Sparky");
    assert_eq!(
        icons.resolve("audio-volume-high-symbolic", None),
        Some(TrayIcon::Symbolic(sparky))
    );
}

#[test]
fn o_tema_so_e_conferido_depois_do_intervalo() {
    let root = tempfile::tempdir().unwrap();
    let (yaru, _) = two_themes(root.path());
    let chosen = std::sync::Arc::new(std::sync::Mutex::new("Yaru".to_owned()));
    let reader = chosen.clone();
    let icons = Icons::watching(
        vec![root.path().to_owned()],
        Box::new(move || reader.lock().map(|name| name.clone()).unwrap_or_default()),
        std::time::Duration::from_secs(3600),
    );
    *chosen.lock().unwrap() = "Sparky".to_owned();
    assert_eq!(icons.theme_name(), "Yaru");
    assert_eq!(
        icons.resolve("audio-volume-high-symbolic", None),
        Some(TrayIcon::Symbolic(yaru))
    );
}

#[test]
fn icone_que_ja_esta_na_barra_e_procurado_de_novo_no_tema_novo() {
    let root = tempfile::tempdir().unwrap();
    let (yaru, sparky) = two_themes(root.path());
    let (icons, chosen) = switching(root.path());
    *chosen.lock().unwrap() = "Sparky".to_owned();
    assert_eq!(
        icons.refreshed(&TrayIcon::Symbolic(yaru)),
        TrayIcon::Symbolic(sparky)
    );
}

#[test]
fn icone_proprio_do_app_e_de_pixels_ficam_como_estao() {
    let root = tempfile::tempdir().unwrap();
    two_themes(root.path());
    let (icons, chosen) = switching(root.path());
    *chosen.lock().unwrap() = "Sparky".to_owned();
    let outside = tempfile::tempdir().unwrap();
    let own = outside.path().join("audio-volume-high-symbolic.svg");
    fs::write(&own, "<svg/>").unwrap();
    assert_eq!(
        icons.refreshed(&TrayIcon::Symbolic(own.clone())),
        TrayIcon::Symbolic(own)
    );
    let pixels = TrayIcon::Pixels {
        width: 1,
        height: 1,
        rgba: vec![0, 0, 0, 0],
    };
    assert_eq!(icons.refreshed(&pixels), pixels);
}

#[test]
fn sem_o_icone_no_tema_novo_mantem_o_atual() {
    let root = tempfile::tempdir().unwrap();
    two_themes(root.path());
    let only = root.path().join("Yaru/scalable/status/steam.png");
    fs::write(&only, "png").unwrap();
    let (icons, chosen) = switching(root.path());
    *chosen.lock().unwrap() = "Sparky".to_owned();
    assert_eq!(
        icons.refreshed(&TrayIcon::File(only.clone())),
        TrayIcon::File(only)
    );
}
