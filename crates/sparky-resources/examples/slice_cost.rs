use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use sparky_resources::application::archive::pack_samples;
use sparky_resources::application::encoding::Sample;
use sparky_resources::application::learning::{Learner, Plan, Verdict, shape};
use sparky_resources::domain::{Activities, Features, METRICS};
use sparky_resources::neural::Hybrid;
use sparky_resources::persistence::{Checkpoint, Kind, Knowledge};
use sparky_resources::platform::storage::DiskStorage;

const SLICE: Duration = Duration::from_millis(40);
const ROUNDS: usize = 15;
const WRITES: usize = 30;

#[derive(Default)]
struct Costs {
    opening: Vec<Duration>,
    training: Vec<Duration>,
    reviewing: Vec<Duration>,
}

fn main() -> io::Result<()> {
    let rows = rows(Plan::default().capacity);
    let mut costs = Costs::default();
    for _ in 0..ROUNDS {
        round(&rows, &mut costs);
    }
    let slices = [&costs.opening, &costs.training, &costs.reviewing];
    let delays: Vec<Duration> = slices.into_iter().flatten().copied().collect();
    report("primeira fatia da sessao", costs.opening);
    report("fatia de treino", costs.training);
    report("fatia de avaliacao", costs.reviewing);
    report("atraso por ciclo (treino)", delays);
    match std::env::args().nth(1) {
        Some(directory) => disk(PathBuf::from(directory), &rows),
        None => {
            println!("gravacao em disco: informe uma pasta vazia para medir");
            Ok(())
        }
    }
}

fn round(rows: &[Sample], costs: &mut Costs) {
    let plan = Plan {
        epochs: 1,
        ..Plan::default()
    };
    let active = Hybrid::new(shape(&plan), 5);
    let mut learner = Learner::new(plan);
    learner.resume(rows.to_vec(), Some(Hybrid::new(shape(&plan), 9)));
    let (_, spent) = slice(&mut learner, &active);
    costs.opening.push(spent);
    loop {
        let (verdict, spent) = slice(&mut learner, &active);
        let finished = verdict != Verdict::Training;
        match finished || learner.is_reviewing() {
            true => costs.reviewing.push(spent),
            false => costs.training.push(spent),
        }
        if finished {
            return;
        }
    }
}

fn slice(learner: &mut Learner, active: &Hybrid) -> (Verdict, Duration) {
    let start = Instant::now();
    let verdict = learner.step(Some(active), start + SLICE);
    (verdict, start.elapsed())
}

fn disk(directory: PathBuf, rows: &[Sample]) -> io::Result<()> {
    let mut knowledge = Knowledge::new(DiskStorage::open(directory)?);
    let model = Hybrid::new(shape(&Plan::default()), 5).params.values;
    let mut history = Vec::with_capacity(WRITES);
    let mut candidate = Vec::with_capacity(WRITES);
    for _ in 0..WRITES {
        history.push(store(&mut knowledge, Kind::History, || {
            pack_samples(rows.iter())
        })?);
        candidate.push(store(&mut knowledge, Kind::Candidate, || model.clone())?);
    }
    report("gravar historico", history);
    report("gravar modelo", candidate);
    knowledge.forget()
}

fn store(
    knowledge: &mut Knowledge<DiskStorage>,
    kind: Kind,
    values: impl FnOnce() -> Vec<f32>,
) -> io::Result<Duration> {
    let start = Instant::now();
    knowledge.store(&Checkpoint {
        kind,
        hardware: 0,
        values: values(),
    })?;
    Ok(start.elapsed())
}

fn rows(count: usize) -> Vec<Sample> {
    (0..count)
        .map(|index| {
            let at = index as f64 * 2.0;
            let value = 50.0 + 30.0 * ((at / 40.0) * std::f64::consts::TAU).sin() as f32;
            let features = METRICS
                .iter()
                .fold(Features::default(), |features, metric| {
                    features.with(*metric, Some(value))
                });
            Sample {
                at,
                features,
                activities: Activities::default(),
            }
        })
        .collect()
}

fn report(label: &str, mut samples: Vec<Duration>) {
    samples.sort();
    let last = samples.len().saturating_sub(1);
    let at = |fraction: f64| {
        let index = (last as f64 * fraction).round() as usize;
        samples.get(index).copied().unwrap_or_default()
    };
    println!(
        "{label:26} n={:4} p50={:>8.2?} p95={:>8.2?} p99={:>8.2?} max={:>8.2?}",
        samples.len(),
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.0)
    );
}
