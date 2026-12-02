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

fn digest(values: &[f32]) -> u64 {
    values.iter().fold(0xcbf2_9ce4_8422_2325, |hash, value| {
        (hash ^ u64::from(value.to_bits())).wrapping_mul(0x0100_0000_01b3)
    })
}

fn predictions(seed: u64) -> Vec<u64> {
    let model = Hybrid::new(SHAPE, seed);
    let mut rng = Rng::seeded(seed + 100);
    [1, 4, 16, 33]
        .into_iter()
        .map(|steps| {
            let window = sequence(&mut rng, steps);
            let context = noise(&mut rng, SHAPE.context);
            digest(&model.predict(&window, &context))
        })
        .collect()
}

fn training(seed: u64) -> (u32, u64) {
    let mut model = Hybrid::new(SHAPE, seed);
    let mut rng = Rng::seeded(seed + 200);
    let window = sequence(&mut rng, 16);
    let context = noise(&mut rng, SHAPE.context);
    let target: Vec<Option<f32>> = (0..SHAPE.outputs)
        .map(|output| (output % 3 != 0).then(|| rng.uniform(0.5)))
        .collect();
    let loss = model.accumulate(&window, &context, &target);
    (loss.to_bits(), digest(&model.params.grads))
}

#[test]
fn a_previsao_mantem_os_mesmos_bits() {
    assert_eq!(
        predictions(3),
        [
            17797604066501902351,
            5982884282047781875,
            18349650899636203374,
            14864660788661790417
        ]
    );
    assert_eq!(
        predictions(20261118),
        [
            10345916866812026474,
            13585822598297127671,
            8757230771854215196,
            8529797357708005495
        ]
    );
}

#[test]
fn o_treino_mantem_a_mesma_perda_e_os_mesmos_gradientes() {
    assert_eq!(training(3), (1056885618, 8472883192531026110));
    assert_eq!(training(20261118), (1065029617, 119318931377377213));
}
