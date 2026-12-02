use super::dense::{Dense, sigmoid};
use super::params::Parameters;
use super::rng::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gru {
    update_input: Dense,
    update_hidden: Dense,
    reset_input: Dense,
    reset_hidden: Dense,
    candidate_input: Dense,
    candidate_hidden: Dense,
    pub hidden: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    input: Vec<f32>,
    previous: Vec<f32>,
    update: Vec<f32>,
    reset: Vec<f32>,
    candidate: Vec<f32>,
    recurrent: Vec<f32>,
    pub output: Vec<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scratch {
    update: Vec<f32>,
    update_recurrent: Vec<f32>,
    reset: Vec<f32>,
    reset_recurrent: Vec<f32>,
    candidate: Vec<f32>,
    recurrent: Vec<f32>,
}

impl Gru {
    pub fn new(params: &mut Parameters, inputs: usize, hidden: usize, rng: &mut Rng) -> Self {
        let mut layer = |size| Dense::new(params, size, hidden, rng);
        Self {
            update_input: layer(inputs),
            update_hidden: layer(hidden),
            reset_input: layer(inputs),
            reset_hidden: layer(hidden),
            candidate_input: layer(inputs),
            candidate_hidden: layer(hidden),
            hidden,
        }
    }

    pub fn inputs(&self) -> usize {
        self.update_input.inputs
    }

    pub fn transplant(&self, from: &Parameters, into: &Gru, to: &mut Parameters) {
        let pairs = [
            (&self.update_input, &into.update_input),
            (&self.update_hidden, &into.update_hidden),
            (&self.reset_input, &into.reset_input),
            (&self.reset_hidden, &into.reset_hidden),
            (&self.candidate_input, &into.candidate_input),
            (&self.candidate_hidden, &into.candidate_hidden),
        ];
        for (source, target) in pairs {
            source.transplant(from, target, to);
        }
    }

    pub fn scratch(&self) -> Scratch {
        let zeros = || vec![0.0; self.hidden];
        Scratch {
            update: zeros(),
            update_recurrent: zeros(),
            reset: zeros(),
            reset_recurrent: zeros(),
            candidate: zeros(),
            recurrent: zeros(),
        }
    }

    pub fn step(
        &self,
        params: &Parameters,
        input: &[f32],
        previous: &[f32],
        scratch: &mut Scratch,
    ) -> Step {
        self.gates(params, input, previous, scratch);
        let output = (0..self.hidden)
            .map(|i| blend(scratch, i, previous[i]))
            .collect();
        Step {
            input: input.to_vec(),
            previous: previous.to_vec(),
            update: scratch.update.clone(),
            reset: scratch.reset.clone(),
            candidate: scratch.candidate.clone(),
            recurrent: scratch.recurrent.clone(),
            output,
        }
    }

    pub fn advance(
        &self,
        params: &Parameters,
        input: &[f32],
        state: &mut [f32],
        scratch: &mut Scratch,
    ) {
        self.gates(params, input, state, scratch);
        for (i, value) in state.iter_mut().enumerate().take(self.hidden) {
            *value = blend(scratch, i, *value);
        }
    }

    fn gates(&self, params: &Parameters, input: &[f32], previous: &[f32], scratch: &mut Scratch) {
        self.update_input
            .forward(params, input, &mut scratch.update);
        self.update_hidden
            .forward(params, previous, &mut scratch.update_recurrent);
        self.reset_input.forward(params, input, &mut scratch.reset);
        self.reset_hidden
            .forward(params, previous, &mut scratch.reset_recurrent);
        self.candidate_input
            .forward(params, input, &mut scratch.candidate);
        self.candidate_hidden
            .forward(params, previous, &mut scratch.recurrent);
        for i in 0..self.hidden {
            scratch.update[i] = sigmoid(scratch.update[i] + scratch.update_recurrent[i]);
            scratch.reset[i] = sigmoid(scratch.reset[i] + scratch.reset_recurrent[i]);
            scratch.candidate[i] =
                (scratch.candidate[i] + scratch.reset[i] * scratch.recurrent[i]).tanh();
        }
    }

    pub fn backward(&self, params: &mut Parameters, step: &Step, gradient: &[f32]) -> Vec<f32> {
        let size = self.hidden;
        let update_sum: Vec<f32> = (0..size)
            .map(|i| {
                gradient[i]
                    * (step.previous[i] - step.candidate[i])
                    * step.update[i]
                    * (1.0 - step.update[i])
            })
            .collect();
        let candidate_sum: Vec<f32> = (0..size)
            .map(|i| {
                gradient[i] * (1.0 - step.update[i]) * (1.0 - step.candidate[i] * step.candidate[i])
            })
            .collect();
        let reset_sum: Vec<f32> = (0..size)
            .map(|i| candidate_sum[i] * step.recurrent[i] * step.reset[i] * (1.0 - step.reset[i]))
            .collect();
        let recurrent: Vec<f32> = (0..size)
            .map(|i| candidate_sum[i] * step.reset[i])
            .collect();
        let mut previous: Vec<f32> = (0..size).map(|i| gradient[i] * step.update[i]).collect();
        self.update_input
            .backward(params, &step.input, &update_sum, None);
        self.reset_input
            .backward(params, &step.input, &reset_sum, None);
        self.candidate_input
            .backward(params, &step.input, &candidate_sum, None);
        self.update_hidden
            .backward(params, &step.previous, &update_sum, Some(&mut previous));
        self.reset_hidden
            .backward(params, &step.previous, &reset_sum, Some(&mut previous));
        self.candidate_hidden
            .backward(params, &step.previous, &recurrent, Some(&mut previous));
        previous
    }
}

fn blend(scratch: &Scratch, i: usize, previous: f32) -> f32 {
    (1.0 - scratch.update[i]) * scratch.candidate[i] + scratch.update[i] * previous
}
