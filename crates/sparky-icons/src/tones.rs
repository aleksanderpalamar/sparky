use sparky_theme::{Mode, Rgb};

use crate::paint::{Paint, Role, blend};

const RED_WEIGHT: f32 = 0.2126;
const GREEN_WEIGHT: f32 = 0.7152;
const BLUE_WEIGHT: f32 = 0.0722;

pub fn stops(paint: &Paint) -> Vec<Rgb> {
    let accent = paint.color(Role::Accent);
    let foreground = paint.color(Role::Foreground);
    match paint.mode() {
        Mode::Dark => vec![accent, foreground],
        Mode::Light => vec![foreground, accent, paint.color(Role::Background)],
    }
}

pub fn tone(stops: &[Rgb], color: Rgb) -> Rgb {
    let Some(last) = stops.len().checked_sub(1) else {
        return color;
    };
    if last == 0 {
        return stops[0];
    }
    let position = luminance(color) * last as f32;
    let index = (position.floor() as usize).min(last - 1);
    blend(stops[index], stops[index + 1], position - index as f32)
}

fn luminance(color: Rgb) -> f32 {
    let value = RED_WEIGHT * f32::from(color.red)
        + GREEN_WEIGHT * f32::from(color.green)
        + BLUE_WEIGHT * f32::from(color.blue);
    (value / 255.0).clamp(0.0, 1.0)
}
