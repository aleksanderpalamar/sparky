use super::hybrid::{Hybrid, Shape};
use super::rng::Rng;

const SHAPE: Shape = Shape {
    steps: 15,
    context: 37,
    memory: 32,
    hidden: 32,
    outputs: 14,
};

fn noise(rng: &mut Rng, size: usize) -> Vec<f32> {
    (0..size).map(|_| rng.uniform(1.0)).collect()
}

fn sequence(rng: &mut Rng, steps: usize) -> Vec<Vec<f32>> {
    (0..steps).map(|_| noise(rng, SHAPE.steps)).collect()
}

fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}

type Case = (Vec<Vec<f32>>, Vec<f32>, Vec<Option<f32>>);

fn cases(seed: u64) -> Vec<Case> {
    let mut rng = Rng::seeded(seed + 100);
    [1, 4, 16, 33]
        .into_iter()
        .map(|steps| {
            let window = sequence(&mut rng, steps);
            let context = noise(&mut rng, SHAPE.context);
            let target = (0..SHAPE.outputs)
                .map(|output| (output % 3 != 0).then(|| rng.uniform(0.5)))
                .collect();
            (window, context, target)
        })
        .collect()
}

#[test]
fn a_previsao_tem_os_mesmos_bits_da_passagem_do_treino() {
    for seed in [3, 20261118] {
        let model = Hybrid::new(SHAPE, seed);
        for (window, context, _) in cases(seed) {
            assert_eq!(
                bits(&model.predict(&window, &context)),
                bits(&model.traced(&window, &context))
            );
        }
    }
}

#[test]
fn a_perda_da_previsao_e_a_mesma_do_treino() {
    for seed in [3, 20261118] {
        let mut model = Hybrid::new(SHAPE, seed);
        for (window, context, target) in cases(seed) {
            let predicted = model.loss(&window, &context, &target);
            let trained = model.accumulate(&window, &context, &target);
            assert_eq!(predicted.to_bits(), trained.to_bits());
        }
    }
}
