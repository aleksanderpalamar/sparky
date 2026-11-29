use crate::domain::grid::ViewMode;

pub const DEFAULT: u16 = 100;
pub const MIN: u16 = 50;
pub const MAX: u16 = 500;
pub const STEP: u16 = 25;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomStep {
    In,
    Out,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    Up,
    Down,
    Still,
}

impl Toward {
    pub fn of(y: f32) -> Self {
        match y {
            y if y > 0.0 => Toward::Up,
            y if y < 0.0 => Toward::Down,
            _ => Toward::Still,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zooms {
    pub grid: u16,
    pub list: u16,
}

impl Default for Zooms {
    fn default() -> Self {
        Self {
            grid: DEFAULT,
            list: DEFAULT,
        }
    }
}

impl Zooms {
    pub fn of(self, mode: ViewMode) -> u16 {
        match mode {
            ViewMode::Grid => self.grid,
            ViewMode::List => self.list,
        }
    }

    pub fn scale(self, mode: ViewMode) -> f32 {
        f32::from(self.of(mode)) / f32::from(DEFAULT)
    }

    pub fn apply(&mut self, mode: ViewMode, step: ZoomStep) {
        let zoom = match mode {
            ViewMode::Grid => &mut self.grid,
            ViewMode::List => &mut self.list,
        };
        *zoom = stepped(*zoom, step);
    }
}

fn stepped(zoom: u16, step: ZoomStep) -> u16 {
    let zoom = zoom.clamp(MIN, MAX);
    match step {
        ZoomStep::Reset => DEFAULT,
        ZoomStep::In => ((zoom - MIN) / STEP + 1)
            .saturating_mul(STEP)
            .saturating_add(MIN)
            .min(MAX),
        ZoomStep::Out => {
            let below = (zoom - MIN).div_ceil(STEP).saturating_sub(1);
            below.saturating_mul(STEP).saturating_add(MIN)
        }
    }
}
