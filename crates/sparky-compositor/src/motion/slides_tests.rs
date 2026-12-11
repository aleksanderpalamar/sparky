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
    let Some((_, leaving)) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    assert_eq!(leaving, &[placement(1), placement(2)]);
}

#[test]
fn janela_levada_junto_nao_sai_com_a_area_antiga() {
    let now = Instant::now();
    let mut slides = Slides::default();
    slides.observe(vec![shown(1, &[1, 2])], now);
    slides.observe(vec![shown(2, &[2])], now);
    let Some((_, leaving)) = slides.on("DP-1", now) else {
        panic!("deveria deslizar");
    };
    assert_eq!(leaving, &[placement(1)]);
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
