use std::time::Instant;

use sparky_tiling::{Rect, WindowId};

use super::genie::{DURATION, Genie, Way};
use super::genies::Genies;

const JANELA: Rect = Rect::new(0, 0, 800, 600);
const ICONE: Rect = Rect::new(380, 700, 40, 40);

fn genio(way: Way, inicio: Instant) -> Genie {
    Genie::new(WindowId(1), JANELA, ICONE, way, inicio)
}

#[test]
fn a_animacao_roda_ate_o_fim_e_depois_some() {
    let inicio = Instant::now();
    let mut genios = Genies::default();
    genios.begin(genio(Way::Minimize, inicio), inicio);
    assert!(genios.animating(inicio));
    assert_eq!(genios.active(inicio).len(), 1);
    assert!(!genios.animating(inicio + DURATION));
    assert!(genios.active(inicio + DURATION).is_empty());
}

#[test]
fn janela_restaurando_e_desenhada_so_pela_animacao() {
    let inicio = Instant::now();
    let mut genios = Genies::default();
    genios.begin(genio(Way::Restore, inicio), inicio);
    assert!(genios.hides(WindowId(1), inicio));
    assert!(!genios.hides(WindowId(2), inicio));
    assert!(!genios.hides(WindowId(1), inicio + DURATION));
}

#[test]
fn clicar_de_novo_no_meio_inverte_sem_pular() {
    let inicio = Instant::now();
    let meio = inicio + DURATION.mul_f32(0.4);
    let mut genios = Genies::default();
    genios.begin(genio(Way::Minimize, inicio), inicio);
    genios.begin(genio(Way::Restore, meio), meio);
    let ativos = genios.active(meio);
    assert_eq!(ativos.len(), 1);
    assert_eq!(ativos[0].0.way, Way::Restore);
    assert!((ativos[0].1 - 0.4).abs() < 0.01);
}
