use super::encoding::Sample;
use super::learning::{Learner, Verdict};
use super::learning_support::{finish, small};
use super::validation::{Errors, validate};
use crate::domain::activity::Activity;
use crate::domain::{Activities, Features, Metric};
use crate::neural::Hybrid;

fn row(index: usize) -> Sample {
    let gap = if index >= 230 { 900.0 } else { 0.0 };
    let jitter = if index.is_multiple_of(7) { 0.5 } else { 0.0 };
    let at = index as f64 * 2.0 + gap + jitter;
    let phase = (at / 40.0) * std::f64::consts::TAU;
    let busy = 50.0 + 30.0 * phase.sin() as f32;
    let memory = (!index.is_multiple_of(11)).then(|| 40.0 + 10.0 * phase.cos() as f32);
    let activities = if index % 50 < 20 {
        Activities::default().with(Activity::Gaming)
    } else {
        Activities::default()
    };
    Sample {
        at,
        features: Features::default()
            .with(Metric::CpuBusy, Some(busy))
            .with(Metric::MemoryUsed, memory),
        activities,
    }
}

fn rows() -> Vec<Sample> {
    (0..400).map(row).collect()
}

fn digest(values: &[f32]) -> u64 {
    values.iter().fold(0xcbf2_9ce4_8422_2325, |hash, value| {
        (hash ^ u64::from(value.to_bits())).wrapping_mul(0x0100_0000_01b3)
    })
}

fn bits(errors: Errors) -> (u64, Option<u64>, usize) {
    (
        errors.statistical.to_bits(),
        errors.neural.map(f64::to_bits),
        errors.count,
    )
}

fn trained() -> (Hybrid, Errors) {
    let mut learner = Learner::new(small());
    for sample in rows() {
        learner.record(sample);
    }
    match finish(&mut learner) {
        Verdict::Promoted(model, errors) => (*model, errors),
        other => panic!("{other:?}"),
    }
}

#[test]
fn o_treino_e_a_validacao_mantem_os_mesmos_bits() {
    let (model, errors) = trained();
    assert_eq!(digest(&model.params.values), 8734296092838874606);
    let expected = (4626050987649874554, Some(4609627318293955558), 394);
    assert_eq!(bits(errors), expected);
    assert_eq!(bits(validate(&rows(), 280, Some(&model))), expected);
}
