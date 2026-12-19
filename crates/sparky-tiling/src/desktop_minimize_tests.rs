use crate::desktop::{Desktop, Style};
use crate::desktop_windows::Opening;
use crate::geometry::Rect;
use crate::ids::{WindowId, WorkspaceId};
use crate::workspace::Layer;

fn desktop_com(ids: &[u64]) -> Desktop {
    let mut desktop = Desktop::new(Style::SPARKY);
    desktop.add_monitor("HDMI-A-1", Rect::new(0, 0, 1920, 1080));
    for id in ids {
        desktop.add_window(WindowId(*id), Opening::Tiled);
    }
    desktop
}

fn mostradas(desktop: &Desktop) -> Vec<WindowId> {
    desktop
        .arrange()
        .into_iter()
        .flat_map(|(_, placements)| placements)
        .map(|placement| placement.window)
        .collect()
}

#[test]
fn janela_minimizada_sai_do_mosaico_e_do_foco_mas_continua_na_area() {
    let mut desktop = desktop_com(&[1, 2]);
    assert!(desktop.minimize(WindowId(2)));
    assert_eq!(mostradas(&desktop), vec![WindowId(1)]);
    assert_eq!(desktop.focused_window(), Some(WindowId(1)));
    assert!(desktop.is_minimized(WindowId(2)));
    assert_eq!(desktop.workspace_of(WindowId(2)), Some(WorkspaceId(1)));
}

#[test]
fn restaurar_devolve_a_janela_ao_mosaico_com_foco() {
    let mut desktop = desktop_com(&[1, 2]);
    desktop.minimize(WindowId(2));
    assert!(desktop.restore(WindowId(2)));
    let mut janelas = mostradas(&desktop);
    janelas.sort();
    assert_eq!(janelas, vec![WindowId(1), WindowId(2)]);
    assert_eq!(desktop.focused_window(), Some(WindowId(2)));
    assert!(!desktop.is_minimized(WindowId(2)));
}

#[test]
fn area_so_com_janela_minimizada_nao_some_ao_trocar_de_area() {
    let mut desktop = desktop_com(&[1]);
    desktop.minimize(WindowId(1));
    desktop.focus_workspace(WorkspaceId(2));
    let areas: Vec<u32> = desktop
        .summaries()
        .iter()
        .map(|summary| summary.id.0)
        .collect();
    assert!(areas.contains(&1));
    desktop.focus_workspace(WorkspaceId(1));
    assert!(desktop.restore(WindowId(1)));
    assert_eq!(mostradas(&desktop), vec![WindowId(1)]);
}

#[test]
fn janela_flutuante_volta_flutuando_no_mesmo_lugar() {
    let mut desktop = desktop_com(&[]);
    desktop.add_window(WindowId(1), Opening::Floating(400, 300));
    desktop.minimize(WindowId(1));
    desktop.restore(WindowId(1));
    let placement = desktop.arrange().remove(0).1.remove(0);
    assert_eq!(placement.layer, Layer::Floating);
    assert_eq!(placement.frame, Rect::new(760, 390, 400, 300));
}

#[test]
fn fechar_janela_minimizada_nao_deixa_resto() {
    let mut desktop = desktop_com(&[1]);
    desktop.minimize(WindowId(1));
    assert!(desktop.remove_window(WindowId(1)));
    assert_eq!(desktop.workspace_of(WindowId(1)), None);
    assert!(!desktop.restore(WindowId(1)));
}

#[test]
fn minimizar_duas_vezes_ou_janela_desconhecida_nao_faz_nada() {
    let mut desktop = desktop_com(&[1]);
    assert!(desktop.minimize(WindowId(1)));
    assert!(!desktop.minimize(WindowId(1)));
    assert!(!desktop.minimize(WindowId(9)));
    assert!(!desktop.restore(WindowId(9)));
}

#[test]
fn focar_janela_minimizada_nao_a_torna_a_janela_focada() {
    let mut desktop = desktop_com(&[1, 2]);
    desktop.minimize(WindowId(2));
    desktop.focus_window(WindowId(2));
    assert_eq!(desktop.focused_window(), Some(WindowId(1)));
}

#[test]
fn janela_em_tela_cheia_ou_maximizada_volta_no_mesmo_estado() {
    for modo in [
        crate::workspace::Fullscreen::Monitor,
        crate::workspace::Fullscreen::Maximized,
    ] {
        let mut desktop = desktop_com(&[1, 2]);
        desktop.focus_window(WindowId(2));
        desktop.toggle_fullscreen(modo);
        desktop.minimize(WindowId(2));
        desktop.restore(WindowId(2));
        let camada = desktop
            .arrange()
            .remove(0)
            .1
            .into_iter()
            .find(|placement| placement.window == WindowId(2))
            .map(|placement| placement.layer);
        assert_eq!(camada, Some(Layer::Fullscreen(modo)));
    }
}
