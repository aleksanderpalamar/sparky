use std::path::PathBuf;

use crate::origin::{Mounted, Origin, read};

const FLATPAK: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/app-flatpak-md.obsidian.Obsidian-48213.scope\n";
const NATIVE: &str = "0::/user.slice/user-1000.slice/session-2.scope\n";

#[test]
fn processo_do_flatpak_e_reconhecido_pelo_cgroup() {
    assert_eq!(
        read(b"", FLATPAK),
        Origin::Flatpak("md.obsidian.Obsidian".to_owned())
    );
}

#[test]
fn processo_de_appimage_e_reconhecido_pelo_ambiente() {
    let environ =
        b"HOME=/home/eu\0APPIMAGE=/home/eu/Apps/Creality.AppImage\0APPDIR=/tmp/.mount_Creal\0";
    assert_eq!(
        read(environ, NATIVE),
        Origin::AppImage(Mounted {
            image: PathBuf::from("/home/eu/Apps/Creality.AppImage"),
            mount: Some(PathBuf::from("/tmp/.mount_Creal")),
        })
    );
}

#[test]
fn variavel_com_nome_parecido_nao_conta() {
    let environ = b"APPIMAGE_EXTRACT=1\0APPIMAGELAUNCHER=/usr/bin/x\0";
    assert_eq!(read(environ, NATIVE), Origin::Native);
}

#[test]
fn caminho_relativo_ou_vazio_nao_e_appimage() {
    assert_eq!(read(b"APPIMAGE=\0", NATIVE), Origin::Native);
    assert_eq!(read(b"APPIMAGE=app.AppImage\0", NATIVE), Origin::Native);
}

#[test]
fn app_comum_continua_nativo() {
    assert_eq!(read(b"HOME=/home/eu\0", NATIVE), Origin::Native);
}

#[test]
fn escopo_flatpak_sem_numero_nao_e_confundido() {
    let cgroup = "0::/user.slice/app.slice/app-flatpak-sem-numero.scope\n";
    assert_eq!(read(b"", cgroup), Origin::Native);
}
