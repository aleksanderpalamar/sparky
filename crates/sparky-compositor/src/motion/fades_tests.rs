use std::time::Instant;

use super::fade::{DURATION, Look, Way};
use super::fades::{Fades, faded};

#[test]
fn so_o_lancador_esmaece() {
    assert!(faded("sparky-launcher"));
    assert!(faded("sparky-launcher-system"));
    assert!(!faded("sparky-dock"));
    assert!(!faded("sparky-bar"));
}

#[test]
fn abertura_some_quando_termina() {
    let start = Instant::now();
    let mut fades = Fades::default();
    fades.begin("sparky-launcher", Way::In, start);
    assert!(fades.animating(start));
    assert!(fades.look("sparky-launcher", start).is_some());
    let end = start + DURATION;
    assert!(!fades.animating(end));
    assert_eq!(fades.look("sparky-launcher", end), None);
}

#[test]
fn fechamento_segura_o_lancador_invisivel_ate_ele_sair() {
    let start = Instant::now();
    let mut fades = Fades::default();
    fades.begin("sparky-launcher", Way::Out, start);
    let end = start + DURATION * 2;
    assert!(!fades.animating(end));
    assert_eq!(
        fades.look("sparky-launcher", end),
        Some(Look {
            opacity: 0.0,
            scale: 0.95
        })
    );
    fades.forget("sparky-launcher");
    assert_eq!(fades.look("sparky-launcher", end), None);
}

#[test]
fn outras_camadas_nao_tem_esmaecimento() {
    let start = Instant::now();
    let mut fades = Fades::default();
    fades.begin("sparky-dock", Way::In, start);
    assert_eq!(fades.look("sparky-dock", start), None);
    assert!(!fades.animating(start));
}
