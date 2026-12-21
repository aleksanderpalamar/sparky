use std::path::PathBuf;

use sparky_xdg::origin::{Mounted, Origin};

use super::adopt::fresh_strays;
use super::test_support::{Memory, Started, dock};
use crate::domain::presence::Seen;
use crate::domain::support::app;

fn creality() -> Seen {
    Seen {
        id: 7,
        origin: Origin::AppImage(Mounted {
            image: PathBuf::from("/apps/Creality.AppImage"),
            mount: Some(PathBuf::from("/tmp/.mount_c")),
        }),
        app_id: "CrealityPrint".to_owned(),
        focused: true,
        visible: true,
    }
}

#[test]
fn appimage_sem_atalho_e_integrado_uma_unica_vez() {
    let memory = Memory::default();
    let mut dock = dock(
        &memory,
        &Started::default(),
        vec![app("firefox", "Firefox")],
    );
    dock.catalogued = true;
    dock.windows = vec![creality()];
    assert_eq!(fresh_strays(&mut dock).len(), 1);
    assert!(fresh_strays(&mut dock).is_empty());
}

#[test]
fn antes_de_ler_os_atalhos_nada_e_integrado() {
    let memory = Memory::default();
    let mut dock = dock(&memory, &Started::default(), Vec::new());
    dock.catalogued = false;
    dock.windows = vec![creality()];
    assert!(fresh_strays(&mut dock).is_empty());
    dock.catalogued = true;
    assert_eq!(fresh_strays(&mut dock).len(), 1);
}

#[test]
fn janela_que_chegou_antes_dos_atalhos_e_integrada_quando_eles_chegam() {
    let memory = Memory::default();
    let mut dock = dock(&memory, &Started::default(), Vec::new());
    dock.catalogued = false;
    let _ = super::update::update(
        &mut dock,
        super::message::Message::Windows(vec![creality()]),
    );
    assert!(dock.tried.is_empty());
    let _ = super::update::update(
        &mut dock,
        super::message::Message::Catalog(vec![app("firefox", "Firefox")]),
    );
    assert!(
        dock.tried
            .contains(&PathBuf::from("/apps/Creality.AppImage"))
    );
}
