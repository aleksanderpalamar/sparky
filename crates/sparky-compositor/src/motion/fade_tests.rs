use std::time::{Duration, Instant};

use super::fade::{DURATION, Fade, Look, Way};

fn after(start: Instant, fraction: f32) -> Instant {
    start + DURATION.mul_f32(fraction)
}

#[test]
fn ao_abrir_comeca_transparente_e_menor() {
    let start = Instant::now();
    let look = Fade::new(Way::In, start).look(start);
    assert_eq!(
        look,
        Look {
            opacity: 0.0,
            scale: 0.95
        }
    );
}

#[test]
fn ao_abrir_termina_opaco_e_no_tamanho_certo() {
    let start = Instant::now();
    let fade = Fade::new(Way::In, start);
    assert_eq!(
        fade.look(after(start, 1.0)),
        Look {
            opacity: 1.0,
            scale: 1.0
        }
    );
    assert!(fade.done(after(start, 1.0)));
    assert!(!fade.done(after(start, 0.5)));
}

#[test]
fn ao_fechar_faz_o_caminho_inverso() {
    let start = Instant::now();
    let fade = Fade::new(Way::Out, start);
    assert_eq!(
        fade.look(start),
        Look {
            opacity: 1.0,
            scale: 1.0
        }
    );
    assert_eq!(
        fade.look(after(start, 1.0)),
        Look {
            opacity: 0.0,
            scale: 0.95
        }
    );
    assert_eq!(
        fade.look(after(start, 3.0)),
        Look {
            opacity: 0.0,
            scale: 0.95
        }
    );
}

#[test]
fn desacelera_no_fim() {
    let start = Instant::now();
    let fade = Fade::new(Way::In, start);
    let half = fade.look(after(start, 0.5)).opacity;
    assert!(half > 0.5 && half < 1.0, "{half}");
}

#[test]
fn dura_cerca_de_duzentos_milissegundos() {
    assert_eq!(DURATION, Duration::from_millis(200));
}
