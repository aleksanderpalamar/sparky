use super::diagnosis::{Phase, Tally};
use super::drill::{Division, divide, practise};
use super::encoding::{Example, Sample, WINDOW, absolute, decode, example_at};
use super::learning::{Learner, Verdict, lesson, shape};
use super::learning_support::{finish, small};
use super::reference::bases;
use super::validation::{Errors, validate};
use crate::domain::activity::Activity;
use crate::domain::{Activities, Features, Metric};
use crate::neural::{Adam, Hybrid};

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

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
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

fn reference_training(rows: &[Sample]) -> Hybrid {
    let plan = small();
    let mut model = Hybrid::still(shape(&plan), plan.seed);
    let mut adam = Adam::new(plan.rate, model.params.len());
    let bases = bases(rows);
    let Division { split, last } = divide(rows.len());
    for _ in 0..plan.epochs {
        let mut cursor = WINDOW;
        while cursor < last {
            let lessons: Vec<Example> = (cursor..(cursor + plan.batch).min(last))
                .filter_map(|end| lesson(rows, &bases, split, end))
                .collect();
            practise(&mut model, &mut adam, &lessons, &plan);
            cursor += plan.batch;
        }
    }
    model
}

fn reference_validation(rows: &[Sample], from: usize, model: &Hybrid) -> Errors {
    let bases = bases(rows);
    let mut phase = Phase::default();
    let mut tally = Tally::default();
    for end in 1..=rows.len() {
        let segment = phase.segment(&rows[end - 1]);
        let (Some(example), Some(base)) = (example_at(rows, &bases, end), bases.get(end - 1))
        else {
            continue;
        };
        if end < from.max(WINDOW) {
            continue;
        }
        let predicted = decode(&model.predict(&example.window, &example.context), base);
        for (output, target) in absolute(&example.targets, base).iter().enumerate() {
            let (Some(target), Some(estimate)) = (*target, base[output]) else {
                continue;
            };
            let neural = predicted[output].map_or(0.0, |value| f64::from((value - target).abs()));
            tally.add(
                segment,
                output,
                neural,
                f64::from((estimate - target).abs()),
            );
        }
    }
    tally.errors(true)
}

#[test]
fn o_treino_com_a_tabela_chega_aos_mesmos_bits_do_treino_exemplo_a_exemplo() {
    let (model, _) = trained();
    let reference = reference_training(&rows());
    assert_eq!(bits(&model.params.values), bits(&reference.params.values));
}

#[test]
fn a_validacao_preparada_uma_vez_da_os_mesmos_erros() {
    let (model, errors) = trained();
    let rows = rows();
    let expected = reference_validation(&rows, 280, &model);
    assert_eq!(validate(&rows, 280, Some(&model)), expected);
    assert_eq!(errors, expected);
}
