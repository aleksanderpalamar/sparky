use super::diagnosis::{Phase, Tally};
use super::encoding::{Sample, WINDOW, absolute, decode};
use super::reference::{Base, bases};
use super::table::{Table, empty};
use crate::neural::Hybrid;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Errors {
    pub statistical: f64,
    pub neural: Option<f64>,
    pub count: usize,
}

pub struct Holdout<'a> {
    rows: &'a [Sample],
    first: usize,
    bases: Vec<Base>,
    table: Table,
}

impl<'a> Holdout<'a> {
    pub fn new(rows: &'a [Sample], from: usize) -> Self {
        let bases = bases(rows);
        let first = from.max(WINDOW);
        let table = Table::build(rows, &bases, first..rows.len() + 1);
        Self {
            rows,
            first,
            bases,
            table,
        }
    }

    pub fn validate(&self, model: Option<&Hybrid>) -> Errors {
        self.tally(model).errors(model.is_some())
    }

    pub fn tally(&self, model: Option<&Hybrid>) -> Tally {
        let mut phase = Phase::default();
        let mut tally = Tally::default();
        let mut example = empty();
        for end in 1..=self.rows.len() {
            let now = &self.rows[end - 1];
            let segment = phase.segment(now);
            if end < self.first || !self.table.fill(end, &mut example) {
                continue;
            }
            let Some(base) = self.bases.get(end - 1) else {
                continue;
            };
            let predicted =
                model.map(|model| decode(&model.predict(&example.window, &example.context), base));
            for (output, target) in absolute(&example.targets, base).iter().enumerate() {
                let (Some(target), Some(estimate)) = (*target, base[output]) else {
                    continue;
                };
                let neural = predicted
                    .as_ref()
                    .and_then(|values| values.get(output).copied().flatten())
                    .map_or(0.0, |value| f64::from((value - target).abs()));
                tally.add(
                    segment,
                    output,
                    neural,
                    f64::from((estimate - target).abs()),
                );
            }
        }
        tally
    }
}

pub fn validate(rows: &[Sample], from: usize, model: Option<&Hybrid>) -> Errors {
    Holdout::new(rows, from).validate(model)
}

pub fn tally(rows: &[Sample], from: usize, model: Option<&Hybrid>) -> Tally {
    Holdout::new(rows, from).tally(model)
}
