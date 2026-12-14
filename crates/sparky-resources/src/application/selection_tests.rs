use super::encoding::Sample;
use super::learning::{Plan, shape};
use super::progress::Outcome;
use super::selection::{Choice, Judged, judge, prefer};
use super::validation::{tally, validate};
use crate::domain::{Activities, Features, Metric};
use crate::neural::Hybrid;

fn flat() -> Vec<Sample> {
    (0..300)
        .map(|index| Sample {
            at: index as f64 * 2.0,
            features: Features::default().with(Metric::CpuBusy, Some(30.0)),
            activities: Activities::default(),
        })
        .collect()
}

fn plan() -> Plan {
    Plan {
        hidden: 4,
        blend: 4,
        ..Plan::default()
    }
}

#[test]
fn sem_candidato_anterior_fica_o_novo() {
    let fresh = tally(&flat(), 210, Some(&Hybrid::new(shape(&plan()), 3)));
    assert!(matches!(prefer(&fresh, None), Choice::Fresh));
}

#[test]
fn fica_o_candidato_que_erra_menos_nos_mesmos_dados() {
    let rows = flat();
    let steady = tally(&rows, 210, Some(&Hybrid::still(shape(&plan()), 3)));
    let noisy = tally(&rows, 210, Some(&Hybrid::new(shape(&plan()), 3)));
    assert!(matches!(prefer(&noisy, Some(&steady)), Choice::Previous));
    assert!(matches!(prefer(&steady, Some(&noisy)), Choice::Fresh));
}

#[test]
fn candidato_recusado_continua_como_ponto_de_partida() {
    let rows = flat();
    let model = Hybrid::new(shape(&plan()), 3);
    let errors = validate(&rows, 210, Some(&model));
    let Judged::Rejected(_, outcome, Some(kept)) = judge(&plan(), model.clone(), errors, None)
    else {
        panic!("deveria ser recusado e guardado")
    };
    assert_eq!(outcome, Outcome::BehindStatistics);
    assert_eq!(kept, model);
}
