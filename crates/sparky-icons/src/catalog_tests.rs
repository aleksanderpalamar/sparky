use std::collections::BTreeSet;

use sparky_theme::{Palette, TerminalPalette};

use super::catalog::{Context, all};
use super::paint::Paint;

fn names() -> BTreeSet<&'static str> {
    all().iter().map(|icon| icon.name).collect()
}

#[test]
fn nenhum_nome_se_repete() {
    assert_eq!(names().len(), all().len());
}

#[test]
fn todo_modelo_e_um_svg_sem_cor_fixa() {
    let paint = Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY);
    for icon in all() {
        assert!(icon.template.starts_with("<svg"), "{}", icon.name);
        assert!(!paint.fill(icon.template).contains('@'), "{}", icon.name);
        let fixas = icon.template.matches('#').count();
        assert_eq!(fixas, 0, "{} tem cor fixa", icon.name);
    }
}

#[test]
fn traz_as_pastas_padrao_do_freedesktop() {
    for name in [
        "folder",
        "user-home",
        "user-desktop",
        "folder-documents",
        "folder-download",
        "folder-music",
        "folder-pictures",
        "folder-videos",
        "folder-publicshare",
        "folder-templates",
        "folder-remote",
    ] {
        assert!(names().contains(name), "falta {name}");
    }
}

#[test]
fn traz_os_tipos_de_arquivo_que_o_gerenciador_procura() {
    for name in [
        "text-x-generic",
        "application-x-generic",
        "text-x-script",
        "application-pdf",
        "image-x-generic",
        "audio-x-generic",
        "video-x-generic",
        "package-x-generic",
        "application-x-archive",
        "x-office-document",
        "x-office-spreadsheet",
        "x-office-presentation",
    ] {
        assert!(names().contains(name), "falta {name}");
    }
}

#[test]
fn traz_os_simbolicos_da_lateral_do_gerenciador() {
    for name in [
        "user-home-symbolic",
        "user-desktop-symbolic",
        "folder-documents-symbolic",
        "folder-download-symbolic",
        "folder-pictures-symbolic",
        "folder-music-symbolic",
        "folder-videos-symbolic",
        "folder-symbolic",
        "drive-harddisk-symbolic",
        "drive-removable-media-symbolic",
        "phone-symbolic",
        "media-eject-symbolic",
        "user-trash-symbolic",
        "document-open-recent-symbolic",
        "starred-symbolic",
        "network-workgroup-symbolic",
        "folder-remote-symbolic",
    ] {
        assert!(names().contains(name), "falta {name}");
    }
}

#[test]
fn os_simbolicos_usam_so_a_cor_do_texto() {
    for icon in all().iter().filter(|icon| icon.name.ends_with("-symbolic")) {
        let cores: BTreeSet<&str> = icon
            .template
            .match_indices('@')
            .collect::<Vec<_>>()
            .chunks(2)
            .filter_map(|par| match par {
                [(inicio, _), (fim, _)] => Some(&icon.template[*inicio..=*fim]),
                _ => None,
            })
            .collect();
        assert_eq!(cores, BTreeSet::from(["@foreground@"]), "{}", icon.name);
    }
}

#[test]
fn cada_icone_fica_na_pasta_do_seu_contexto() {
    let pastas: Vec<Context> = all().iter().map(|icon| icon.context).collect();
    assert!(pastas.contains(&Context::Places));
    assert!(pastas.contains(&Context::MimeTypes));
    assert!(pastas.contains(&Context::Actions));
}

#[test]
fn traz_a_marca_e_os_apps_nativos() {
    for name in [
        "sparky",
        "sparky-files",
        "sparky-terminal",
        "sparky-settings",
        "sparky-monitor",
        "sparky-store",
        "sparky-image",
        "sparky-shot",
        "sparky-launcher",
        "sparky-notifications",
    ] {
        let icon = all().into_iter().find(|icon| icon.name == name);
        assert_eq!(icon.map(|icon| icon.context), Some(Context::Apps), "{name}");
    }
}

#[test]
fn traz_os_simbolicos_que_a_barra_procura() {
    for name in [
        "audio-volume-high-symbolic",
        "audio-volume-medium-symbolic",
        "audio-volume-low-symbolic",
        "audio-volume-muted-symbolic",
        "audio-input-microphone-symbolic",
        "audio-headphones-symbolic",
        "audio-speakers-symbolic",
        "bluetooth-symbolic",
        "bluetooth-active-symbolic",
        "bluetooth-disabled-symbolic",
        "network-wireless-symbolic",
        "network-wireless-connected-symbolic",
        "network-wireless-acquiring-symbolic",
        "network-wireless-signal-excellent-symbolic",
        "network-wireless-signal-good-symbolic",
        "network-wireless-signal-ok-symbolic",
        "network-wireless-signal-weak-symbolic",
        "network-wireless-signal-none-symbolic",
        "network-wired-symbolic",
        "network-wired-no-route-symbolic",
        "network-offline-symbolic",
        "network-vpn-symbolic",
        "video-display-symbolic",
        "computer-symbolic",
        "sparky-agents-symbolic",
        "preferences-system-notifications-symbolic",
        "notifications-disabled-symbolic",
        "sparky-pomodoro-symbolic",
        "sparky-terminal-symbolic",
    ] {
        assert!(names().contains(name), "falta {name}");
    }
}

#[test]
fn icone_de_app_de_terceiro_nunca_e_substituido() {
    assert!(!names().iter().any(|name| name.starts_with("steam")));
}

#[test]
fn icones_de_app_nao_tem_placa_atras_do_desenho() {
    for icon in all().iter().filter(|icon| icon.context == Context::Apps) {
        assert!(!icon.template.contains("@raised@"), "{}", icon.name);
        assert!(
            !icon.template.contains(r#"width="56" height="56""#),
            "{}",
            icon.name
        );
    }
}
