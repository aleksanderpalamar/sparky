use crate::glass::GlassRect;
use crate::message::{Reply, Request};
use crate::minimize::Toggle;
use crate::window::WindowInfo;

#[test]
fn o_clique_na_dock_leva_as_janelas_e_o_icone() {
    let request = Request::Toggle {
        windows: vec![3, 7],
        namespace: "sparky-dock".to_owned(),
        icon: GlassRect {
            x: 400,
            y: 30,
            width: 52,
            height: 52,
        },
    };
    let json = serde_json::to_string(&request).unwrap_or_default();
    assert_eq!(
        json,
        r#"{"request":"toggle","windows":[3,7],"namespace":"sparky-dock","icon":{"x":400,"y":30,"width":52,"height":52}}"#
    );
    assert_eq!(serde_json::from_str::<Request>(&json).ok(), Some(request));
}

#[test]
fn a_resposta_diz_se_minimizou_restaurou_ou_nao_achou_janela() {
    for (outcome, name) in [
        (Toggle::Minimized, "minimized"),
        (Toggle::Restored, "restored"),
        (Toggle::Absent, "absent"),
    ] {
        let json = serde_json::to_string(&Reply::Toggled { outcome }).unwrap_or_default();
        assert_eq!(json, format!(r#"{{"reply":"toggled","outcome":"{name}"}}"#));
    }
}

#[test]
fn lista_de_janelas_antiga_sem_id_e_sem_minimizada_continua_valida() {
    let json = r#"{"app_id":"a","pid":null,"workspace":1,"visible":true,"focused":false,"fullscreen":false}"#;
    let Ok(info) = serde_json::from_str::<WindowInfo>(json) else {
        panic!("janela antiga recusada");
    };
    assert_eq!(info.id, 0);
    assert!(!info.minimized);
}
