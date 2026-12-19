use sparky_ipc::{WindowInfo, WorkspaceInfo};

use super::monitor::{Strip, monitors};

fn area(id: u32, monitor: &str) -> WorkspaceInfo {
    WorkspaceInfo {
        id,
        monitor: monitor.to_owned(),
        windows: 1,
        visible: true,
        focused: false,
    }
}

fn janela(workspace: u32, fullscreen: bool) -> WindowInfo {
    WindowInfo {
        id: 1,
        app_id: "jogo".to_owned(),
        pid: None,
        workspace: Some(workspace),
        visible: true,
        focused: false,
        fullscreen,
        minimized: false,
    }
}

#[test]
fn so_o_monitor_com_tela_cheia_fica_sem_a_barra() {
    let achados = monitors(
        vec!["DP-1".to_owned(), "HDMI-A-1".to_owned()],
        &[area(1, "DP-1"), area(2, "HDMI-A-1")],
        &[janela(1, false), janela(2, true)],
    );
    let barras: Vec<_> = achados
        .iter()
        .map(|monitor| (monitor.name.as_str(), monitor.strip))
        .collect();
    assert_eq!(
        barras,
        [("DP-1", Strip::Shown), ("HDMI-A-1", Strip::Hidden)]
    );
}
