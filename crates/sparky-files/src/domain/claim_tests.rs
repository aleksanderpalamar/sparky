use std::path::PathBuf;

use super::claim::Claim;
use crate::domain::transfer::{Action, Step};

fn passo(source: &str, target: &str, action: Action) -> Step {
    Step {
        source: PathBuf::from(source),
        target: PathBuf::from(target),
        action,
        replace: false,
    }
}

fn de(passos: &[Step]) -> Claim {
    Claim::of(passos)
}

#[test]
fn dois_movimentos_do_mesmo_item_conflitam() {
    let mover = [passo("/a/x", "/b/x", Action::Move)];
    assert!(de(&mover).clashes(&de(&mover)));
}

#[test]
fn copias_da_mesma_origem_para_lugares_diferentes_seguem_juntas() {
    let para_b = de(&[passo("/a/x", "/b/x", Action::Copy)]);
    let para_c = de(&[passo("/a/x", "/c/x", Action::Copy)]);
    assert!(!para_b.clashes(&para_c));
}

#[test]
fn escrever_dentro_do_que_outro_le_conflita() {
    let copiar_pasta = de(&[passo("/a/pasta", "/b/pasta", Action::Copy)]);
    let mover_dentro = de(&[passo("/c/y", "/a/pasta/y", Action::Move)]);
    assert!(copiar_pasta.clashes(&mover_dentro));
    assert!(mover_dentro.clashes(&copiar_pasta));
}

#[test]
fn mover_o_arquivo_que_esta_sendo_extraido_conflita() {
    let extrair = Claim::reading(&[PathBuf::from("/a/z.zip")]);
    let mover = de(&[passo("/a/z.zip", "/b/z.zip", Action::Move)]);
    assert!(extrair.clashes(&mover));
    assert!(!extrair.clashes(&de(&[passo("/c/q", "/d/q", Action::Move)])));
}
