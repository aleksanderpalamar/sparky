use std::time::{Duration, Instant};

use sparky_tiling::{Rect, WindowId};

pub const DURATION: Duration = Duration::from_millis(420);
const FORM_SPAN: f32 = 0.56;
const EASE_IN: f32 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Minimize,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genie {
    pub window: WindowId,
    pub frame: Rect,
    pub icon: Rect,
    pub way: Way,
    started: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    pub bounds: Rect,
    pub window: [f32; 4],
    pub mouth: [f32; 3],
    pub form: f32,
    pub slide: f32,
}

impl Genie {
    pub fn new(window: WindowId, frame: Rect, icon: Rect, way: Way, started: Instant) -> Self {
        Self {
            window,
            frame,
            icon,
            way,
            started,
        }
    }

    pub fn moment(&self, now: Instant) -> Option<f32> {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f32();
        let progress = elapsed / DURATION.as_secs_f32();
        if progress >= 1.0 {
            return None;
        }
        Some(match self.way {
            Way::Minimize => progress,
            Way::Restore => 1.0 - progress,
        })
    }

    pub fn aimed(self, frame: Rect, icon: Rect) -> Self {
        Self {
            frame,
            icon,
            ..self
        }
    }

    pub fn reversed(&self, now: Instant) -> Self {
        let (way, edge) = match self.way {
            Way::Minimize => (Way::Restore, 1.0),
            Way::Restore => (Way::Minimize, 0.0),
        };
        let moment = self.moment(now).unwrap_or(edge);
        let progress = match way {
            Way::Minimize => moment,
            Way::Restore => 1.0 - moment,
        };
        let started = now.checked_sub(DURATION.mul_f32(progress)).unwrap_or(now);
        Self {
            way,
            started,
            ..*self
        }
    }
}

pub fn form(t: f32) -> f32 {
    let s = (t / FORM_SPAN).clamp(0.0, 1.0);
    (1.0 - (std::f32::consts::PI * s).cos()) / 2.0
}

pub fn slide(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let speed = 1.0 / (1.0 - EASE_IN / 2.0);
    match t < EASE_IN {
        true => speed * t * t / (2.0 * EASE_IN),
        false => speed * (t - EASE_IN / 2.0),
    }
}

pub fn shape(frame: Rect, icon: Rect, t: f32) -> Shape {
    let left = frame.x.min(icon.x);
    let top = frame.y.min(icon.y);
    let right = frame.right().max(icon.right());
    let bottom = frame.bottom().max(icon.bottom());
    let bounds = Rect::new(left, top, right - left, bottom - top);
    let x = |value: i32| (value - left) as f32;
    let y = |value: i32| (value - top) as f32;
    Shape {
        bounds,
        window: [x(frame.x), y(frame.y), x(frame.right()), y(frame.bottom())],
        mouth: [x(icon.x), x(icon.right()), y(icon.y)],
        form: form(t),
        slide: slide(t),
    }
}
