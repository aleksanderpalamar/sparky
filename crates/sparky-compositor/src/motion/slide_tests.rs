use std::time::{Duration, Instant};

use sparky_tiling::WorkspaceId;

use super::slide::{DURATION, Offsets, Slide};

fn at(start: Instant, fraction: f32) -> Instant {
    start + DURATION.mul_f32(fraction)
}

#[test]
fn numero_maior_desliza_para_a_esquerda() {
    let start = Instant::now();
    let slide = Slide::new(WorkspaceId(1), WorkspaceId(2), 1000, start);
    assert_eq!(
        slide.offsets(start),
        Offsets {
            leaving: 0,
            arriving: 1000
        }
    );
    assert_eq!(
        slide.offsets(at(start, 1.0)),
        Offsets {
            leaving: -1000,
            arriving: 0
        }
    );
}

#[test]
fn numero_menor_desliza_para_a_direita() {
    let start = Instant::now();
    let slide = Slide::new(WorkspaceId(3), WorkspaceId(1), 1000, start);
    assert_eq!(
        slide.offsets(start),
        Offsets {
            leaving: 0,
            arriving: -1000
        }
    );
    assert_eq!(
        slide.offsets(at(start, 1.0)),
        Offsets {
            leaving: 1000,
            arriving: 0
        }
    );
}

#[test]
fn as_duas_areas_andam_juntas() {
    let start = Instant::now();
    let slide = Slide::new(WorkspaceId(1), WorkspaceId(2), 1000, start);
    let middle = slide.offsets(at(start, 0.5));
    assert_eq!(middle.arriving - middle.leaving, 1000);
    assert!(middle.arriving > 0 && middle.arriving < 500, "{middle:?}");
}

#[test]
fn termina_em_um_quarto_de_segundo() {
    let start = Instant::now();
    let slide = Slide::new(WorkspaceId(1), WorkspaceId(2), 1000, start);
    assert_eq!(DURATION, Duration::from_millis(250));
    assert!(!slide.done(at(start, 0.9)));
    assert!(slide.done(at(start, 1.0)));
}

#[test]
fn pode_comecar_de_uma_posicao_ja_deslocada() {
    let start = Instant::now();
    let slide = Slide::starting_at(WorkspaceId(2), WorkspaceId(3), 1000, 1500, start);
    assert_eq!(
        slide.offsets(start),
        Offsets {
            leaving: 500,
            arriving: 1500
        }
    );
    assert_eq!(
        slide.offsets(at(start, 1.0)),
        Offsets {
            leaving: -1000,
            arriving: 0
        }
    );
}
