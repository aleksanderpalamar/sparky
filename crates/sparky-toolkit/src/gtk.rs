use sparky_theme::{FONT_FAMILY, Palette};

use crate::template::fill;

pub const MARK: &str = "@define-color sparky_background";

const TEMPLATE: &str = include_str!("gtk.css");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Version {
    Three,
    Four,
}

impl Version {
    fn outline(self) -> &'static str {
        match self {
            Version::Three => "\n  -gtk-outline-radius: 0;",
            Version::Four => "",
        }
    }
}

pub fn stylesheet(palette: &Palette, version: Version) -> String {
    fill(
        TEMPLATE,
        &[
            ("background", &palette.background.hex()),
            ("raised", &palette.lighter_background.hex()),
            ("foreground", &palette.foreground.hex()),
            ("dim", &palette.dark_foreground.hex()),
            ("accent", &palette.accent.hex()),
            ("selection", &palette.selection.hex()),
            ("muted", &palette.muted.hex()),
            ("urgent", &palette.urgent.hex()),
            ("font", FONT_FAMILY),
            ("outline", version.outline()),
        ],
    )
}
