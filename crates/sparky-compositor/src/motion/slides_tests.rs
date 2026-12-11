use std::time::Instant;

use sparky_tiling::{Layer, Placement, Rect, WindowId, WorkspaceId};

use super::slide::DURATION;
use super::slides::{Shown, Slides};

fn placement(window: u64) -> Placement {
    Placement {
        window: WindowId(window),
        frame: Rect::new(0, 0, 100, 100),
        layer: Layer::Tiled,
        focused: false,
    }
}

fn shown(workspace: u32, windows: &[u64]) -> Shown {
    Shown {
        output: "DP-1".to_owned(),
        workspace: WorkspaceId(workspace),
        width: 1000,
        placements: windows.iter().copied().map(placement).collect(),
    }
}

#[test]
fn a_primeira_vista_nao_anima() {
    let now = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1])], now);
    assert!(!slides.animating(now));
    assert!(slides.on("DP-1", now).is_none());
}

#[test]
fn trocar_de_area_desliza_com_as_janelas_que_saem() {
    let now = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1, 2])], now);
    slides.observe(vec![shown(2, &[3])], now);
    assert!(slides.animating(now));
    let Some(frame) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    assert_eq!(
        frame.departing,
        vec![(0, &[placement(1), placement(2)][..])]
    );
}

#[test]
fn janela_levada_junto_nao_sai_com_a_area_antiga() {
    let now = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1, 2])], now);
    slides.observe(vec![shown(2, &[2])], now);
    let Some(frame) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    assert_eq!(frame.departing, vec![(0, &[placement(1)][..])]);
}

#[test]
fn mesma_area_nao_reinicia_o_deslize() {
    let now = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1])], now);
    slides.observe(vec![shown(2, &[])], now);
    slides.observe(vec![shown(2, &[4])], now + DURATION);
    assert!(!slides.animating(now + DURATION));
    assert!(slides.on("DP-1", now + DURATION).is_none());
}

fn halfway(start: Instant) -> Instant {
    start + DURATION / 5
}

#[test]
fn nova_troca_no_meio_continua_de_onde_a_area_esta() {
    let start = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1])], start);
    slides.observe(vec![shown(2, &[2])], start);
    let now = halfway(start);
    let Some(before) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    let (shown_two, shown_one) = (before.arriving, before.departing[0].0);
    slides.observe(vec![shown(3, &[3])], now);
    let Some(after) = slides.on("DP-1", now) else {
        panic!("deveria continuar deslizando");
    };
    assert_eq!(after.departing[0], (shown_two, &[placement(2)][..]));
    assert_eq!(after.departing[1], (shown_one, &[placement(1)][..]));
    assert_eq!(after.arriving, shown_two + 1000);
}

#[test]
fn voltar_no_meio_inverte_sem_saltar() {
    let start = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1])], start);
    slides.observe(vec![shown(2, &[2])], start);
    let now = halfway(start);
    let Some(before) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    let (shown_two, shown_one) = (before.arriving, before.departing[0].0);
    slides.observe(vec![shown(1, &[1])], now);
    let Some(after) = slides.on("DP-1", now) else {
        panic!("deveria continuar deslizando");
    };
    assert_eq!(after.arriving, shown_one);
    assert_eq!(after.departing, vec![(shown_two, &[placement(2)][..])]);
}
