use std::time::Instant;

use sparky_tiling::{Rect, WindowId};

use super::genie::{DURATION, Genie, Way, form, shape, slide};

const JANELA: Rect = Rect::new(8, 36, 944, 500);
const ICONE: Rect = Rect::new(400, 560, 44, 44);

fn perto(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

#[test]
fn o_funil_se_forma_como_no_video_de_referencia() {
    assert!(perto(form(0.0), 0.0));
    assert!(perto(form(0.104), 0.083));
    assert!(perto(form(0.401), 0.814));
    assert!(perto(form(0.633), 1.0));
    assert!(perto(form(1.0), 1.0));
}

#[test]
fn a_janela_desce_como_no_video_de_referencia() {
    assert!(perto(slide(0.0), 0.0));
    assert!(perto(slide(0.104), 0.016));
    assert!(perto(slide(0.401), 0.250));
    assert!(perto(slide(0.633), 0.541));
    assert!(perto(slide(0.829), 0.786));
    assert!(perto(slide(0.952), 0.940));
    assert!(perto(slide(1.0), 1.0));
}

#[test]
fn o_desenho_cobre_a_janela_e_o_icone() {
    let forma = shape(JANELA, ICONE, 0.5);
    assert_eq!(forma.bounds, Rect::new(8, 36, 944, 568));
    assert_eq!(forma.window, [0.0, 0.0, 944.0, 500.0]);
    assert_eq!(forma.mouth, [392.0, 436.0, 524.0]);
}

#[test]
fn minimizar_corre_para_frente_e_restaurar_para_tras() {
    let inicio = Instant::now();
    let meio = inicio + DURATION.mul_f32(0.25);
    let fim = inicio + DURATION;
    let minimizando = Genie::new(WindowId(1), JANELA, ICONE, Way::Minimize, inicio);
    let restaurando = Genie::new(WindowId(1), JANELA, ICONE, Way::Restore, inicio);
    assert!(perto(minimizando.moment(meio).unwrap_or(-1.0), 0.25));
    assert!(perto(restaurando.moment(meio).unwrap_or(-1.0), 0.75));
    assert_eq!(minimizando.moment(fim), None);
    assert_eq!(restaurando.moment(fim), None);
}

#[test]
fn inverter_no_meio_continua_de_onde_esta() {
    let inicio = Instant::now();
    let meio = inicio + DURATION.mul_f32(0.3);
    let indo = Genie::new(WindowId(1), JANELA, ICONE, Way::Minimize, inicio);
    let voltando = indo.reversed(meio);
    assert!(perto(voltando.moment(meio).unwrap_or(-1.0), 0.3));
    assert!(perto(
        voltando
            .moment(meio + DURATION.mul_f32(0.1))
            .unwrap_or(-1.0),
        0.2
    ));
}
