use std::collections::VecDeque;

use super::drill::{Division, divide, practise};
use super::encoding::{Example, Sample, WINDOW};
use super::plan::{Plan, shape};
use super::reference::bases;
use super::review::Review;
use super::table::Table;
use crate::neural::{Adam, Hybrid};

pub struct Practice {
    model: Hybrid,
    adam: Adam,
    rows: Vec<Sample>,
    table: Table,
    lessons: Vec<Example>,
    division: Division,
    cursor: usize,
    epoch: usize,
    updates: usize,
}

impl Practice {
    pub fn start(plan: &Plan, history: &VecDeque<Sample>, origin: Option<&Hybrid>) -> Self {
        let model = origin
            .cloned()
            .unwrap_or_else(|| Hybrid::still(shape(plan), plan.seed));
        let adam = Adam::new(plan.rate, model.params.len());
        let rows: Vec<Sample> = history.iter().copied().collect();
        let bases = bases(&rows);
        let division = divide(rows.len());
        let Division { split, last } = division;
        let table = Table::build(&rows[..split], &bases[..split], WINDOW..last);
        Self {
            model,
            adam,
            rows,
            table,
            lessons: Vec::with_capacity(plan.batch),
            division,
            cursor: WINDOW,
            epoch: 0,
            updates: 0,
        }
    }

    pub fn advance(&mut self, plan: &Plan, more: &mut impl FnMut() -> bool) {
        while !self.finished(plan) && more() {
            self.batch(plan);
        }
    }

    pub fn finished(&self, plan: &Plan) -> bool {
        self.epoch >= plan.epochs
    }

    pub fn epoch(&self) -> usize {
        self.epoch
    }

    pub fn updates(&self) -> usize {
        self.updates
    }

    #[cfg(test)]
    pub fn model(&self) -> &Hybrid {
        &self.model
    }

    pub fn into_review(self) -> Review {
        Review::new(self.rows, self.division.split, self.model)
    }

    fn batch(&mut self, plan: &Plan) {
        let last = self.division.last;
        let ends = self.cursor..(self.cursor + plan.batch).min(last);
        let count = self.table.batch(ends, &mut self.lessons);
        let lessons = &self.lessons[..count];
        if practise(&mut self.model, &mut self.adam, lessons, plan) > 0 {
            self.updates += 1;
        }
        self.cursor += plan.batch;
        if self.cursor >= last {
            self.cursor = WINDOW;
            self.epoch += 1;
        }
    }
}
