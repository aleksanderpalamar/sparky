use std::path::Path;

use sparky_theme::{FONT_FAMILY, Palette, Rgb};

use crate::template::fill;

const STYLESHEET: &str = include_str!("qt.qss");

const BLACK: Rgb = Rgb::new(0, 0, 0);
const WHITE: Rgb = Rgb::new(0xff, 0xff, 0xff);

pub fn colors(palette: &Palette) -> String {
    let active = roles(palette, palette.foreground);
    let disabled = roles(palette, palette.muted);
    format!(
        "[ColorScheme]\nactive_colors={active}\ndisabled_colors={disabled}\ninactive_colors={active}\n"
    )
}

pub fn stylesheet(palette: &Palette) -> String {
    fill(
        STYLESHEET,
        &[
            ("background", &palette.background.hex()),
            ("foreground", &palette.foreground.hex()),
            ("accent", &palette.accent.hex()),
            ("selection", &palette.selection.hex()),
            ("muted", &palette.muted.hex()),
            ("font", FONT_FAMILY),
        ],
    )
}

pub fn settings(scheme: &Path, stylesheet: &Path) -> String {
    format!(
        "[Appearance]\ncolor_scheme_path={}\ncustom_palette=true\nstyle=Fusion\nstandard_dialogs=default\nicon_theme=Sparky\n\n[Interface]\nstylesheets={}\n",
        scheme.display(),
        stylesheet.display()
    )
}

fn roles(palette: &Palette, text: Rgb) -> String {
    [
        text,
        palette.selection,
        palette.muted,
        palette.muted,
        palette.background,
        palette.lighter_background,
        text,
        WHITE,
        text,
        palette.background,
        palette.lighter_background,
        BLACK,
        palette.selection,
        palette.foreground,
        palette.accent,
        palette.accent,
        palette.lighter_background,
        WHITE,
        palette.background,
        palette.foreground,
        palette.dark_foreground,
    ]
    .iter()
    .map(|color| format!("#ff{}", &color.hex()[1..]))
    .collect::<Vec<_>>()
    .join(", ")
}
