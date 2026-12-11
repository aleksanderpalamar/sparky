use std::f32::consts::PI;

pub const PERIOD: f32 = 0.6;
pub const LIMIT: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounce {
    until: f32,
}

impl Bounce {
    pub fn new() -> Self {
        Self { until: LIMIT }
    }

    pub fn land(&mut self, elapsed: f32) {
        let hops = (elapsed.max(0.0) / PERIOD).ceil().max(1.0);
        self.until = self.until.min(hops * PERIOD);
    }

    pub fn lift(&self, elapsed: f32) -> Option<f32> {
        let elapsed = elapsed.max(0.0);
        (elapsed < self.until).then(|| (elapsed / PERIOD * PI).sin().abs())
    }
}

impl Default for Bounce {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hop {
    pub id: String,
    pub started: std::time::Instant,
    pub bounce: Bounce,
    pub lift: f32,
}

impl Hop {
    pub fn new(id: &str, started: std::time::Instant) -> Self {
        Self {
            id: id.to_owned(),
            started,
            bounce: Bounce::new(),
            lift: 0.0,
        }
    }

    pub fn elapsed(&self, now: std::time::Instant) -> f32 {
        now.saturating_duration_since(self.started).as_secs_f32()
    }
}
