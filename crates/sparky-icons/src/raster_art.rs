use std::io::Cursor;

use image::imageops::{self, FilterType};
use image::{ImageFormat, Rgba, RgbaImage};
use sparky_theme::Rgb;

use crate::tones::tone;

pub const SIZES: [u32; 6] = [32, 48, 64, 96, 128, 256];
const GRID: u32 = 64;
const TILE: (u32, u32) = (4, 60);
const LOGO: (u32, u32) = (12, 52);

pub fn tiles(bytes: &[u8], tile: Rgb, stops: &[Rgb]) -> Option<Vec<(u32, Vec<u8>)>> {
    let mut logo = image::load_from_memory(bytes).ok()?.to_rgba8();
    for pixel in logo.pixels_mut() {
        let color = tone(stops, Rgb::new(pixel[0], pixel[1], pixel[2]));
        *pixel = premultiplied(Rgba([color.red, color.green, color.blue, pixel[3]]));
    }
    SIZES
        .iter()
        .map(|size| Some((*size, encode(&tile_at(&logo, tile, *size))?)))
        .collect()
}

fn tile_at(logo: &RgbaImage, tile: Rgb, size: u32) -> RgbaImage {
    let mut canvas = RgbaImage::new(size, size);
    let (start, end) = (scaled(size, TILE.0), scaled(size, TILE.1));
    for x in start..end {
        for y in start..end {
            canvas.put_pixel(x, y, Rgba([tile.red, tile.green, tile.blue, 255]));
        }
    }
    let (from, to) = (scaled(size, LOGO.0), scaled(size, LOGO.1));
    let mut small = imageops::resize(logo, to - from, to - from, FilterType::Lanczos3);
    for pixel in small.pixels_mut() {
        *pixel = straight(*pixel);
    }
    imageops::overlay(&mut canvas, &small, i64::from(from), i64::from(from));
    canvas
}

fn scaled(size: u32, units: u32) -> u32 {
    (size * units + GRID / 2) / GRID
}

fn premultiplied(Rgba([red, green, blue, alpha]): Rgba<u8>) -> Rgba<u8> {
    let scale = |channel: u8| ((u16::from(channel) * u16::from(alpha) + 127) / 255) as u8;
    Rgba([scale(red), scale(green), scale(blue), alpha])
}

fn straight(Rgba([red, green, blue, alpha]): Rgba<u8>) -> Rgba<u8> {
    if alpha == 0 {
        return Rgba([0, 0, 0, 0]);
    }
    let scale = |channel: u8| {
        ((u16::from(channel) * 255 + u16::from(alpha) / 2) / u16::from(alpha)).min(255) as u8
    };
    Rgba([scale(red), scale(green), scale(blue), alpha])
}

fn encode(image: &RgbaImage) -> Option<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).ok()?;
    Some(bytes.into_inner())
}
