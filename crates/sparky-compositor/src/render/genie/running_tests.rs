use std::time::Instant;

use sparky_tiling::{Rect, WindowId};

use super::running;
use crate::motion::genie::{Genie, Way};
use crate::motion::genies::Genies;

fn genios(agora: Instant) -> Genies {
    let mut genios = Genies::default();
    let genio = Genie::new(
        WindowId(1),
        Rect::new(0, 0, 800, 600),
        Rect::new(380, 700, 40, 40),
        Way::Minimize,
        agora,
    );
    genios.begin(genio, agora);
    genios
}

#[test]
fn com_a_sessao_bloqueada_nenhuma_animacao_e_desenhada() {
    let agora = Instant::now();
    assert!(running(true, &genios(agora), agora).is_empty());
}

#[test]
fn com_a_sessao_livre_a_animacao_em_curso_e_desenhada() {
    let agora = Instant::now();
    assert_eq!(running(false, &genios(agora), agora).len(), 1);
}
