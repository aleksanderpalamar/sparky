use std::path::PathBuf;

use sparky_xdg::origin::{Mounted, Origin};

use super::app::App;
use super::presence::{Presence, Seen, presence};
use super::support::app;

fn seen(app_id: &str, focused: bool) -> Seen {
    Seen {
        id: 1,
        origin: sparky_xdg::origin::Origin::Native,
        app_id: app_id.to_owned(),
        focused,
        visible: true,
    }
}

#[test]
fn sem_janela_o_aplicativo_esta_fechado() {
    assert_eq!(
        presence(&app("firefox", "Firefox"), &[seen("steam", true)]),
        Presence::Closed
    );
}

#[test]
fn janela_com_o_mesmo_id_indica_execucao_e_foco() {
    let firefox = app("firefox", "Firefox");
    assert_eq!(
        presence(&firefox, &[seen("Firefox", false)]),
        Presence::Running
    );
    assert_eq!(
        presence(&firefox, &[seen("firefox", false), seen("firefox", true)]),
        Presence::Focused
    );
}

#[test]
fn reconhece_a_classe_declarada_o_programa_e_o_id_reverso() {
    let code = App {
        window_class: Some("Code".to_owned()),
        ..app("visual-studio-code", "Code")
    };
    assert_eq!(presence(&code, &[seen("code", false)]), Presence::Running);
    let mut nautilus = app("org.gnome.Nautilus", "Arquivos");
    nautilus.launch.arguments = vec!["/usr/bin/nautilus".to_owned()];
    assert_eq!(
        presence(&nautilus, &[seen("nautilus", false)]),
        Presence::Running
    );
    assert_eq!(
        presence(
            &app("com.valvesoftware.Steam", "Steam"),
            &[seen("steam", false)]
        ),
        Presence::Running
    );
}

fn de(origin: Origin, app_id: &str) -> Seen {
    Seen {
        origin,
        ..seen(app_id, false)
    }
}

fn appimage(caminho: &str) -> Origin {
    Origin::AppImage(Mounted {
        image: PathBuf::from(caminho),
        mount: None,
    })
}

#[test]
fn janela_de_flatpak_e_do_app_com_o_mesmo_id_mesmo_com_outro_nome() {
    let slack = app("com.slack.Slack", "Slack");
    let janela = de(Origin::Flatpak("com.slack.Slack".to_owned()), "electron");
    assert_eq!(presence(&slack, &[janela]), Presence::Running);
}

#[test]
fn janela_de_appimage_e_do_atalho_que_abre_o_mesmo_arquivo() {
    let mut studio = app("lm-studio", "LM Studio");
    studio.launch.arguments = vec!["/home/eu/.local/bin/lm-studio.AppImage".to_owned()];
    let janela = de(
        appimage("/home/eu/.local/bin/lm-studio.AppImage"),
        "LM Studio",
    );
    assert_eq!(presence(&studio, &[janela]), Presence::Running);
}

#[test]
fn janela_de_outro_appimage_nao_e_do_atalho() {
    let mut studio = app("lm-studio", "LM Studio");
    studio.launch.arguments = vec!["/home/eu/.local/bin/lm-studio.AppImage".to_owned()];
    let janela = de(appimage("/home/eu/Apps/Outro.AppImage"), "Outro");
    assert_eq!(presence(&studio, &[janela]), Presence::Closed);
}
