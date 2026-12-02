use super::encoding::{Example, Sample, WINDOW, example_at};
use super::reference::bases;
use super::table::{Table, empty};
use crate::domain::activity::Activity;
use crate::domain::{Activities, Features, Metric};

fn rows() -> Vec<Sample> {
    (0..160_usize)
        .map(|index| {
            let gap = if index >= 70 { 900.0 } else { 0.0 };
            let at = index as f64 * 2.0 + gap + if index.is_multiple_of(5) { 0.3 } else { 0.0 };
            Sample {
                at,
                features: Features::default()
                    .with(Metric::CpuBusy, Some((index % 13) as f32 * 7.0))
                    .with(
                        Metric::MemoryUsed,
                        (!index.is_multiple_of(4)).then_some(55.0),
                    ),
                activities: if index % 30 < 9 {
                    Activities::default().with(Activity::Gaming)
                } else {
                    Activities::default()
                },
            }
        })
        .collect()
}

fn filled(table: &Table, end: usize, reused: &mut Example) -> Option<Example> {
    table.fill(end, reused).then(|| reused.clone())
}

#[test]
fn a_tabela_reproduz_cada_exemplo_mesmo_reaproveitando_o_buffer() {
    let rows = rows();
    let bases = bases(&rows);
    for limit in [rows.len(), 120] {
        let (rows, bases) = (&rows[..limit], &bases[..limit]);
        let table = Table::build(rows, bases, WINDOW..limit + 1);
        let mut reused = empty();
        for end in 0..=limit + 2 {
            assert_eq!(
                filled(&table, end, &mut reused),
                example_at(rows, bases, end),
                "fim {end} com {limit} linhas"
            );
        }
    }
}

#[test]
fn o_lote_traz_so_os_exemplos_prontos_na_ordem() {
    let rows = rows();
    let bases = bases(&rows);
    let table = Table::build(&rows, &bases, WINDOW..rows.len());
    let expected: Vec<Example> = (60..100)
        .filter_map(|end| example_at(&rows, &bases, end))
        .collect();
    let mut lessons = Vec::new();
    let count = table.batch(60..100, &mut lessons);
    assert_eq!(&lessons[..count], expected.as_slice());
    let again = table.batch(60..100, &mut lessons);
    assert_eq!(&lessons[..again], expected.as_slice());
}
