use super::baseline::Baseline;
use super::encoding::{OUTPUTS, Sample};
use super::reference::{arrival, base, bases};
use crate::domain::{Activities, Features, METRICS, Metric};

fn rows() -> Vec<Sample> {
    (0..40)
        .map(|index| Sample {
            at: f64::from(index) * 2.0,
            features: Features::default()
                .with(Metric::CpuBusy, Some(f64::from(index % 7) as f32 * 10.0))
                .with(Metric::MemoryUsed, Some(40.0)),
            activities: Activities::default(),
        })
        .collect()
}

#[test]
fn a_referencia_do_treino_e_a_mesma_do_servico_ao_vivo() {
    let rows = rows();
    let offline = bases(&rows);
    let mut baseline = Baseline::default();
    for (sample, expected) in rows.iter().zip(&offline) {
        let insights = baseline.observe(sample.at, &sample.features);
        assert_eq!(&base(&insights), expected);
    }
}

#[test]
fn metrica_sem_leitura_fica_sem_referencia() {
    let last = bases(&rows()).pop().unwrap_or([None; OUTPUTS]);
    assert!(last[0].is_some());
    assert_eq!(last[1], Some(40.0));
    assert_eq!(last[Metric::GpuBusy as usize], None);
    assert_eq!(last[METRICS.len() + Metric::GpuBusy as usize], None);
}

fn linear(future: &[Sample], when: f64, tolerance: f64) -> Option<&Sample> {
    future
        .iter()
        .find(|sample| sample.at >= when)
        .filter(|sample| sample.at <= when + tolerance)
}

fn at(times: &[f64]) -> Vec<Sample> {
    times
        .iter()
        .map(|time| Sample {
            at: *time,
            features: Features::default(),
            activities: Activities::default(),
        })
        .collect()
}

#[test]
fn a_chegada_por_busca_binaria_encontra_a_mesma_amostra_da_busca_linear() {
    let series = [
        at(&[]),
        at(&[5.0]),
        at(&[0.0, 2.0, 2.0, 2.0, 4.0, 10.0, 10.0, 70.0, 71.5, 700.0]),
        at(&(0..300)
            .map(|index| f64::from(index) * 2.0)
            .collect::<Vec<_>>()),
    ];
    let moments = [
        -1.0, 0.0, 1.9, 2.0, 2.1, 9.0, 10.0, 40.0, 69.9, 600.0, 701.0,
    ];
    for future in &series {
        for when in moments {
            for tolerance in [0.0, 5.0, 30.0] {
                let expected = linear(future, when, tolerance).map(|sample| sample as *const _);
                let found = arrival(future, when, tolerance).map(|sample| sample as *const _);
                assert_eq!(found, expected, "when={when} tolerance={tolerance}");
            }
        }
    }
}
