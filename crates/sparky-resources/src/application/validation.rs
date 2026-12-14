use super::diagnosis::{Phase, Tally};
use super::encoding::{Example, Sample, WINDOW, absolute, decode};
use super::reference::{Base, bases};
use super::table::{Table, empty};
use crate::neural::Hybrid;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Errors {
    pub statistical: f64,
    pub neural: Option<f64>,
    pub count: usize,
}

pub struct Holdout {
    rows: Vec<Sample>,
    first: usize,
    bases: Vec<Base>,
    table: Table,
}

pub struct Pass {
    seen: usize,
    phase: Phase,
    tally: Tally,
    example: Example,
}

impl Pass {
    pub fn seen(&self) -> usize {
        self.seen
    }

    pub fn into_tally(self) -> Tally {
        self.tally
    }
}

impl Holdout {
    pub fn new(rows: Vec<Sample>, from: usize) -> Self {
        let bases = bases(&rows);
        let first = from.max(WINDOW);
        let table = Table::build(&rows, &bases, first..rows.len() + 1);
        Self {
            rows,
            first,
            bases,
            table,
        }
    }

    pub fn pass(&self) -> Pass {
        Pass {
            seen: 0,
            phase: Phase::default(),
            tally: Tally::default(),
            example: empty(),
        }
    }

    pub fn advance(
        &self,
        pass: &mut Pass,
        model: Option<&Hybrid>,
        more: &mut impl FnMut() -> bool,
    ) -> bool {
        while let Some(now) = self.rows.get(pass.seen) {
            if !more() {
                return false;
            }
            pass.seen += 1;
            self.measure(pass, now, model);
        }
        true
    }

    fn measure(&self, pass: &mut Pass, now: &Sample, model: Option<&Hybrid>) {
        let end = pass.seen;
        let segment = pass.phase.segment(now);
        if end < self.first || !self.table.fill(end, &mut pass.example) {
            return;
        }
        let Some(base) = self.bases.get(end - 1) else {
            return;
        };
        let example = &pass.example;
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
            pass.tally.add(
                segment,
                output,
                neural,
                f64::from((estimate - target).abs()),
            );
        }
    }
}

pub fn validate(rows: &[Sample], from: usize, model: Option<&Hybrid>) -> Errors {
    tally(rows, from, model).errors(model.is_some())
}

pub fn tally(rows: &[Sample], from: usize, model: Option<&Hybrid>) -> Tally {
    let holdout = Holdout::new(rows.to_vec(), from);
    let mut pass = holdout.pass();
    holdout.advance(&mut pass, model, &mut || true);
    pass.into_tally()
}
