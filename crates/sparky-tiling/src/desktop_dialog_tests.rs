use crate::desktop::{Desktop, Style};
use crate::desktop_windows::Opening;
use crate::geometry::Rect;
use crate::ids::{WindowId, WorkspaceId};
use crate::workspace::{Layer, Placement};

fn desktop_com(ids: &[u64]) -> Desktop {
    let mut desktop = Desktop::new(Style::SPARKY);
    desktop.add_monitor("HDMI-A-1", Rect::new(0, 0, 1920, 1080));
    for id in ids {
        desktop.add_window(WindowId(*id), Opening::Tiled);
    }
    desktop
}

fn posicao(desktop: &Desktop, id: u64) -> Option<Placement> {
    desktop
        .arrange()
        .into_iter()
        .flat_map(|(_, placements)| placements)
        .find(|placement| placement.window == WindowId(id))
}

fn dialogo(parent: Option<u64>, width: i32, height: i32) -> Opening {
    Opening::Dialog {
        parent: parent.map(WindowId),
        width,
        height,
    }
}

#[test]
fn o_dialogo_abre_no_proprio_tamanho_centralizado_sobre_a_janela_mae() {
    let mut desktop = desktop_com(&[1, 2]);
    let Some(mae) = posicao(&desktop, 2) else {
        panic!("sem a janela-mãe");
    };
    desktop.add_window(WindowId(3), dialogo(Some(2), 580, 250));
    let Some(placement) = posicao(&desktop, 3) else {
        panic!("sem o diálogo");
    };
    assert_eq!(placement.layer, Layer::Floating);
    assert_eq!(
        (placement.frame.x, placement.frame.y),
        (
            mae.frame.x + (mae.frame.width - 580) / 2,
            mae.frame.y + (mae.frame.height - 250) / 2
        )
    );
    assert_eq!(placement.frame.width, 580);
    assert_eq!(placement.frame.height, 250);
}

#[test]
fn dialogo_sem_janela_mae_conhecida_abre_no_centro_da_tela_no_proprio_tamanho() {
    let mut desktop = desktop_com(&[1]);
    desktop.add_window(WindowId(2), dialogo(None, 400, 200));
    let Some(placement) = posicao(&desktop, 2) else {
        panic!("sem o diálogo");
    };
    assert_eq!(placement.frame.width, 400);
    assert_eq!(placement.frame.height, 200);
    assert_eq!(placement.frame.x + placement.frame.width / 2, 960);
}

#[test]
fn dialogo_maior_que_a_janela_mae_nao_sai_da_tela() {
    let mut desktop = desktop_com(&[]);
    desktop.add_window(WindowId(1), Opening::Floating(300, 200));
    let Some(mae) = posicao(&desktop, 1) else {
        panic!("sem a janela-mãe");
    };
    desktop.set_floating_frame(
        WindowId(1),
        Rect::new(1800, 900, mae.frame.width, mae.frame.height),
    );
    desktop.add_window(WindowId(2), dialogo(Some(1), 600, 400));
    let Some(placement) = posicao(&desktop, 2) else {
        panic!("sem o diálogo");
    };
    assert!(placement.frame.x + placement.frame.width <= 1920);
    assert!(placement.frame.y + placement.frame.height <= 1080);
    assert_eq!((placement.frame.width, placement.frame.height), (600, 400));
}

#[test]
fn o_dialogo_fica_na_area_da_janela_mae() {
    let mut desktop = desktop_com(&[1]);
    desktop.focus_workspace(WorkspaceId(2));
    desktop.add_window(WindowId(2), dialogo(Some(1), 400, 200));
    assert_eq!(desktop.workspace_of(WindowId(2)), Some(WorkspaceId(1)));
}
