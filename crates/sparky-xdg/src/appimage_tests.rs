use std::path::Path;

use crate::appimage::{desktop_name, rewrite, slug};
use crate::desktop_entry::DesktopEntry;

const ORIGINAL: &str = "[Desktop Entry]
Name=CrealityPrint
Exec=AppRun %F
TryExec=AppRun
Icon=CrealityPrint
Type=Application
Categories=Graphics;

[Desktop Action Nova]
Name=Nova janela
Exec=AppRun --new
";

#[test]
fn o_nome_do_arquivo_vira_um_identificador_simples() {
    let image = Path::new("/apps/CrealityPrint-V7.3.3_x86_64.AppImage");
    assert_eq!(slug(image).as_deref(), Some("crealityprint-v7-3-3-x86-64"));
    assert_eq!(
        desktop_name("lm-studio"),
        "sparky-appimage-lm-studio.desktop"
    );
}

#[test]
fn arquivo_sem_nome_nao_tem_identificador() {
    assert_eq!(slug(Path::new("/apps/.AppImage")), None);
}

#[test]
fn o_atalho_passa_a_abrir_o_proprio_appimage() {
    let image = Path::new("/home/eu/Apps/Creality Print.AppImage");
    let icon = Path::new("/home/eu/.local/share/sparky/appimage/creality.png");
    let text = rewrite(ORIGINAL, image, Some(icon)).unwrap_or_default();
    let entry = DesktopEntry::parse(&text);
    let entry = entry.as_ref();
    assert_eq!(
        entry.and_then(|entry| entry.exec.as_deref()),
        Some("\"/home/eu/Apps/Creality Print.AppImage\" %F")
    );
    assert_eq!(
        entry.and_then(|entry| entry.try_exec.as_deref()),
        Some("/home/eu/Apps/Creality Print.AppImage")
    );
    assert_eq!(
        entry.and_then(|entry| entry.icon.as_deref()),
        Some("/home/eu/.local/share/sparky/appimage/creality.png")
    );
    assert!(text.contains("Exec=\"/home/eu/Apps/Creality Print.AppImage\" --new"));
    assert!(!text.contains("AppRun"));
}

#[test]
fn sem_icone_mantem_o_nome_original() {
    let text = rewrite(ORIGINAL, Path::new("/a/b.AppImage"), None).unwrap_or_default();
    assert!(text.contains("Icon=CrealityPrint\n"));
}

#[test]
fn caminho_com_caracter_especial_e_recusado() {
    assert_eq!(rewrite(ORIGINAL, Path::new("/a/$x.AppImage"), None), None);
}

#[test]
fn arquivo_que_nao_e_aplicativo_e_recusado() {
    let link = "[Desktop Entry]\nName=Site\nType=Link\nURL=https://x\n";
    assert_eq!(rewrite(link, Path::new("/a/b.AppImage"), None), None);
}

#[test]
fn porcentagem_no_caminho_vira_literal_no_exec() {
    let image = Path::new("/home/eu/100%/Tool.AppImage");
    let text = rewrite(ORIGINAL, image, None).unwrap_or_default();
    let entry = DesktopEntry::parse(&text);
    let entry = entry.as_ref();
    assert_eq!(
        entry.and_then(|entry| entry.exec.as_deref()),
        Some("\"/home/eu/100%%/Tool.AppImage\" %F")
    );
    assert_eq!(
        entry.and_then(|entry| entry.try_exec.as_deref()),
        Some("/home/eu/100%/Tool.AppImage")
    );
    assert_eq!(
        crate::desktop_entry::command_of("\"/home/eu/100%%/Tool.AppImage\" %F"),
        "\"/home/eu/100%/Tool.AppImage\""
    );
}
