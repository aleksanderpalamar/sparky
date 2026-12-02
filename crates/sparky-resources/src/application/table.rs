use std::ops::Range;

use super::encoding::{
    CONTEXT_INPUTS, Example, OUTPUTS, STEP_INPUTS, Sample, WINDOW, elapsed_input, example_at,
    step_input,
};
use super::reference::Base;

pub struct Table {
    ends: Range<usize>,
    steps: Vec<f32>,
    contexts: Vec<f32>,
    targets: Vec<Option<f32>>,
    ready: Vec<bool>,
}

impl Table {
    pub fn build(rows: &[Sample], bases: &[Base], ends: Range<usize>) -> Self {
        let count = ends.len();
        let mut table = Self {
            ends: ends.clone(),
            steps: inputs(rows),
            contexts: vec![0.0; count * CONTEXT_INPUTS],
            targets: vec![None; count * OUTPUTS],
            ready: vec![false; count],
        };
        for (slot, end) in ends.enumerate() {
            let Some(example) = example_at(rows, bases, end) else {
                continue;
            };
            table.contexts[slot * CONTEXT_INPUTS..(slot + 1) * CONTEXT_INPUTS]
                .copy_from_slice(&example.context);
            table.targets[slot * OUTPUTS..(slot + 1) * OUTPUTS].copy_from_slice(&example.targets);
            table.ready[slot] = true;
        }
        table
    }

    pub fn fill(&self, end: usize, example: &mut Example) -> bool {
        let Some(slot) = self.slot(end) else {
            return false;
        };
        let start = end - WINDOW;
        example.window.resize_with(WINDOW, Vec::new);
        for (offset, step) in example.window.iter_mut().enumerate() {
            let row = (start + offset) * STEP_INPUTS;
            step.clear();
            step.extend_from_slice(&self.steps[row..row + STEP_INPUTS]);
        }
        if let Some(opening) = example.window.first_mut().and_then(|step| step.last_mut()) {
            *opening = elapsed_input(0.0);
        }
        example.context.clear();
        example
            .context
            .extend_from_slice(&self.contexts[slot * CONTEXT_INPUTS..(slot + 1) * CONTEXT_INPUTS]);
        example.targets.clear();
        example
            .targets
            .extend_from_slice(&self.targets[slot * OUTPUTS..(slot + 1) * OUTPUTS]);
        true
    }

    pub fn batch(&self, ends: Range<usize>, lessons: &mut Vec<Example>) -> usize {
        let mut count = 0;
        for end in ends {
            if lessons.len() == count {
                lessons.push(empty());
            }
            if self.fill(end, &mut lessons[count]) {
                count += 1;
            }
        }
        count
    }

    fn slot(&self, end: usize) -> Option<usize> {
        let slot = end.checked_sub(self.ends.start)?;
        self.ready.get(slot).copied()?.then_some(slot)
    }
}

pub fn empty() -> Example {
    Example {
        window: Vec::new(),
        context: Vec::new(),
        targets: Vec::new(),
    }
}

fn inputs(rows: &[Sample]) -> Vec<f32> {
    let mut previous = rows.first().map_or(0.0, |sample| sample.at);
    rows.iter()
        .flat_map(|sample| {
            let input = step_input(sample, sample.at - previous);
            previous = sample.at;
            input
        })
        .collect()
}
