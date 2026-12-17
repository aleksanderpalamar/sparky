use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::palette::{Mode, Palette};
use crate::rgb::Rgb;
use crate::terminal::TerminalPalette;
use crate::wallpapers;

const VICE: &str = include_str!("../../../data/themes/sparky-vice/colors.toml");
const TEXT: f64 = 4.5;
const SHAPE: f64 = 3.0;

#[test]
fn o_sparky_vice_e_escuro_com_destaque_rosa() {
    let palette = Palette::from_colors(VICE);
    assert_eq!(palette.mode, Mode::Dark);
    assert_eq!(Some(palette.accent), Rgb::parse("#ff6fae"));
    assert_eq!(Some(palette.background), Rgb::parse("#1f1530"));
}

#[test]
fn os_textos_do_sparky_vice_sao_legiveis_nas_superficies() {
    let palette = Palette::from_colors(VICE);
    for ground in [palette.background, palette.lighter_background] {
        for text in [
            palette.foreground,
            palette.bright_foreground,
            palette.dark_foreground,
        ] {
            assert!(contrast(text, ground) >= TEXT, "{text:?} sobre {ground:?}");
        }
        for shape in [palette.accent, palette.urgent, palette.cyan] {
            assert!(
                contrast(shape, ground) >= SHAPE,
                "{shape:?} sobre {ground:?}"
            );
        }
    }
    assert!(contrast(palette.bright_foreground, palette.selection) >= TEXT);
}

#[test]
fn as_cores_do_terminal_vice_sao_distintas_e_legiveis() {
    let terminal = TerminalPalette::from_colors(VICE);
    let colors = &terminal.ansi[1..7];
    for color in colors {
        assert!(contrast(*color, terminal.background) >= TEXT, "{color:?}");
    }
    let distinct: BTreeSet<_> = colors
        .iter()
        .map(|color| (color.red, color.green, color.blue))
        .collect();
    assert_eq!(distinct.len(), colors.len());
}

#[test]
fn o_papel_de_parede_do_vice_e_o_original_em_webp_leve() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/wallpapers");
    let images = wallpapers::of_theme(&[root], "sparky-vice");
    let names: Vec<_> = images
        .iter()
        .filter_map(|image| image.file_name())
        .collect();
    assert_eq!(names, ["1-sunset-beach.webp"]);
    for image in images {
        assert_eq!(
            image.extension().and_then(|extension| extension.to_str()),
            Some("webp")
        );
        let size = std::fs::metadata(&image).map_or(u64::MAX, |data| data.len());
        assert!(size < 1_500_000, "{} tem {size} bytes", image.display());
    }
}

fn contrast(first: Rgb, second: Rgb) -> f64 {
    let (first, second) = (luminance(first), luminance(second));
    (first.max(second) + 0.05) / (first.min(second) + 0.05)
}

fn luminance(color: Rgb) -> f64 {
    let [red, green, blue] = [color.red, color.green, color.blue].map(|channel| {
        let channel = f64::from(channel) / 255.0;
        match channel <= 0.04045 {
            true => channel / 12.92,
            false => ((channel + 0.055) / 1.055).powf(2.4),
        }
    });
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}
