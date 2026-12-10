use crate::cycle::{Cycle, Phase};
use crate::settings::Settings;

fn depois(mut cycle: Cycle, vezes: usize, settings: &Settings) -> Cycle {
    for _ in 0..vezes {
        cycle = cycle.next(settings);
    }
    cycle
}

#[test]
fn comeca_no_foco_do_primeiro_ciclo() {
    assert_eq!(
        Cycle::first(),
        Cycle {
            phase: Phase::Focus,
            round: 1
        }
    );
}

#[test]
fn foco_leva_a_pausa_curta_e_ela_ao_proximo_ciclo() {
    let settings = Settings::default();
    let pausa = Cycle::first().next(&settings);
    assert_eq!(
        pausa,
        Cycle {
            phase: Phase::ShortBreak,
            round: 1
        }
    );
    assert_eq!(
        pausa.next(&settings),
        Cycle {
            phase: Phase::Focus,
            round: 2
        }
    );
}

#[test]
fn o_ultimo_foco_leva_a_pausa_longa() {
    let settings = Settings::default();
    let ultimo_foco = depois(Cycle::first(), 6, &settings);
    assert_eq!(
        ultimo_foco,
        Cycle {
            phase: Phase::Focus,
            round: 4
        }
    );
    assert_eq!(
        ultimo_foco.next(&settings),
        Cycle {
            phase: Phase::LongBreak,
            round: 4
        }
    );
}

#[test]
fn a_pausa_longa_recomeca_a_contagem() {
    let settings = Settings::default();
    assert_eq!(depois(Cycle::first(), 8, &settings), Cycle::first());
}

#[test]
fn escolher_uma_fase_mantem_o_ciclo() {
    let cycle = Cycle {
        phase: Phase::Focus,
        round: 3,
    };
    assert_eq!(
        cycle.with_phase(Phase::LongBreak),
        Cycle {
            phase: Phase::LongBreak,
            round: 3
        }
    );
}

#[test]
fn menos_ciclos_trazem_o_ciclo_atual_para_dentro() {
    let settings = Settings {
        cycles: 2,
        ..Settings::default()
    };
    let cycle = Cycle {
        phase: Phase::Focus,
        round: 4,
    };
    assert_eq!(cycle.within(&settings).round, 2);
}

#[test]
fn reduzir_os_ciclos_durante_a_pausa_curta_leva_a_pausa_longa() {
    let settings = Settings {
        cycles: 3,
        ..Settings::default()
    };
    let pausa = Cycle {
        phase: Phase::ShortBreak,
        round: 3,
    };
    assert_eq!(
        pausa.next(&settings),
        Cycle {
            phase: Phase::LongBreak,
            round: 3
        }
    );
}
