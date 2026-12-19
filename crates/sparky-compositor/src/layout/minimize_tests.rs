use sparky_tiling::WindowId;

use super::minimize::{Candidate, Plan, plan};

fn janela(id: u64, here: bool, minimized: bool) -> Candidate {
    Candidate {
        window: WindowId(id),
        here,
        minimized,
    }
}

#[test]
fn sem_janela_na_area_atual_a_dock_abre_o_aplicativo() {
    assert_eq!(plan(&[]), Plan::Absent);
    assert_eq!(plan(&[janela(1, false, false)]), Plan::Absent);
}

#[test]
fn janela_visivel_na_area_atual_e_minimizada() {
    let plano = plan(&[janela(1, true, false), janela(2, false, false)]);
    assert_eq!(plano, Plan::Minimize(vec![WindowId(1)]));
}

#[test]
fn todas_minimizadas_na_area_atual_voltam_juntas() {
    let plano = plan(&[
        janela(1, true, true),
        janela(2, true, true),
        janela(3, false, true),
    ]);
    assert_eq!(plano, Plan::Restore(vec![WindowId(1), WindowId(2)]));
}

#[test]
fn com_uma_visivel_e_outra_minimizada_minimiza_a_visivel() {
    let plano = plan(&[janela(1, true, true), janela(2, true, false)]);
    assert_eq!(plano, Plan::Minimize(vec![WindowId(2)]));
}
