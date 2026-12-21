use std::collections::HashSet;
use std::path::PathBuf;

use sparky_xdg::origin::{Mounted, Origin};

use super::presence::Seen;
use super::strays::strays;
use super::support::app;

fn janela(origin: Origin) -> Seen {
    Seen {
        id: 1,
        origin,
        app_id: "CrealityPrint".to_owned(),
        focused: false,
        visible: true,
    }
}

fn montado(caminho: &str) -> Mounted {
    Mounted {
        image: PathBuf::from(caminho),
        mount: Some(PathBuf::from("/tmp/.mount_x")),
    }
}

#[test]
fn appimage_sem_atalho_precisa_ser_integrado() {
    let janelas = [janela(Origin::AppImage(montado("/apps/Creality.AppImage")))];
    let achados = strays(&[app("firefox", "Firefox")], &janelas, &HashSet::new());
    assert_eq!(achados, vec![montado("/apps/Creality.AppImage")]);
}

#[test]
fn appimage_ja_tentado_ou_com_atalho_fica_como_esta() {
    let janelas = [janela(Origin::AppImage(montado("/apps/Creality.AppImage")))];
    let tentados = HashSet::from([PathBuf::from("/apps/Creality.AppImage")]);
    assert!(strays(&[], &janelas, &tentados).is_empty());
    let mut creality = app("creality", "Creality");
    creality.launch.arguments = vec!["/apps/Creality.AppImage".to_owned()];
    assert!(strays(&[creality], &janelas, &HashSet::new()).is_empty());
}

#[test]
fn duas_janelas_do_mesmo_appimage_integram_uma_vez() {
    let janelas = [
        janela(Origin::AppImage(montado("/apps/Creality.AppImage"))),
        janela(Origin::AppImage(montado("/apps/Creality.AppImage"))),
    ];
    assert_eq!(strays(&[], &janelas, &HashSet::new()).len(), 1);
}

#[test]
fn janelas_nativas_e_flatpak_nao_sao_integradas() {
    let janelas = [
        janela(Origin::Native),
        janela(Origin::Flatpak("org.gimp.GIMP".to_owned())),
    ];
    assert!(strays(&[], &janelas, &HashSet::new()).is_empty());
}
