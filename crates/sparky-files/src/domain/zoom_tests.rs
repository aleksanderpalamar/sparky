use super::grid::ViewMode;
use super::zoom::{DEFAULT, MAX, MIN, ZoomStep, Zooms};

#[test]
fn ampliar_e_reduzir_andam_de_25_em_25_entre_50_e_500() {
    let mut zooms = Zooms::default();
    zooms.apply(ViewMode::Grid, ZoomStep::In);
    assert_eq!(zooms.grid, 125);
    zooms.apply(ViewMode::Grid, ZoomStep::Out);
    zooms.apply(ViewMode::Grid, ZoomStep::Out);
    assert_eq!(zooms.grid, 75);
    for _ in 0..40 {
        zooms.apply(ViewMode::Grid, ZoomStep::Out);
    }
    assert_eq!(zooms.grid, MIN);
    for _ in 0..40 {
        zooms.apply(ViewMode::Grid, ZoomStep::In);
    }
    assert_eq!(zooms.grid, MAX);
}

#[test]
fn valor_fora_do_passo_vai_para_o_passo_seguinte_ou_anterior() {
    let mut zooms = Zooms {
        grid: 110,
        list: 110,
    };
    zooms.apply(ViewMode::Grid, ZoomStep::In);
    zooms.apply(ViewMode::List, ZoomStep::Out);
    assert_eq!((zooms.grid, zooms.list), (125, 100));
}

#[test]
fn cada_modo_tem_o_proprio_zoom_e_restaurar_volta_ao_padrao() {
    let mut zooms = Zooms::default();
    zooms.apply(ViewMode::List, ZoomStep::In);
    assert_eq!(zooms.of(ViewMode::Grid), DEFAULT);
    assert_eq!(zooms.of(ViewMode::List), 125);
    assert!((zooms.scale(ViewMode::List) - 1.25).abs() < f32::EPSILON);
    zooms.apply(ViewMode::List, ZoomStep::Reset);
    assert_eq!(zooms, Zooms::default());
}
