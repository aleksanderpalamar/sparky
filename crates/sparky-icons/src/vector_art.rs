use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sparky_theme::Rgb;

use crate::tones::tone;

const NAMED: [(&str, Rgb); 2] = [
    ("white", Rgb::new(255, 255, 255)),
    ("black", Rgb::new(0, 0, 0)),
];
const PAINTED: [&str; 3] = ["fill", "stroke", "color"];

pub fn wrap(tile: Rgb, svg: &str) -> String {
    format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">"#,
            r#"<rect x="4" y="4" width="56" height="56" fill="{tile}"/>"#,
            r#"<image x="12" y="12" width="40" height="40" href="data:image/svg+xml;base64,{data}"/>"#,
            "</svg>\n"
        ),
        tile = tile.hex(),
        data = STANDARD.encode(svg),
    )
}

pub fn recolor(svg: &str, stops: &[Rgb]) -> String {
    let mut out = String::with_capacity(svg.len());
    let mut copied = 0;
    let mut index = 0;
    while index < svg.len() {
        match color_at(svg, index) {
            Some((length, color)) => {
                out.push_str(&svg[copied..index]);
                out.push_str(&tone(stops, color).hex());
                index += length;
                copied = index;
            }
            None => index += 1,
        }
    }
    out.push_str(&svg[copied..]);
    out
}

fn color_at(svg: &str, index: usize) -> Option<(usize, Rgb)> {
    let head = svg.get(..index)?;
    let tail = svg.get(index..)?;
    match tail.as_bytes().first()? {
        b'#' => hex(head, tail),
        b'r' => rgb(head, tail),
        b'w' | b'b' => named(head, tail),
        _ => None,
    }
}

fn hex(head: &str, tail: &str) -> Option<(usize, Rgb)> {
    if ["url(", "href=\"", "href='"]
        .iter()
        .any(|start| head.ends_with(start))
    {
        return None;
    }
    let digits = tail[1..].bytes().take_while(u8::is_ascii_hexdigit).count();
    if !matches!(digits, 3 | 6) || continues(tail, digits + 1) {
        return None;
    }
    Some((digits + 1, Rgb::parse(&tail[..digits + 1])?))
}

fn rgb(head: &str, tail: &str) -> Option<(usize, Rgb)> {
    if !tail.starts_with("rgb(") || head.bytes().last().is_some_and(is_word) {
        return None;
    }
    let end = tail.find(')')?;
    let channels: Vec<u8> = tail[4..end]
        .split(',')
        .map(|part| part.trim().parse().ok())
        .collect::<Option<_>>()?;
    let [red, green, blue] = channels[..] else {
        return None;
    };
    Some((end + 1, Rgb::new(red, green, blue)))
}

fn named(head: &str, tail: &str) -> Option<(usize, Rgb)> {
    let (name, color) = NAMED.iter().find(|(name, _)| tail.starts_with(name))?;
    if continues(tail, name.len()) || !painted(head) {
        return None;
    }
    Some((name.len(), *color))
}

fn painted(head: &str) -> bool {
    let head = head.trim_end();
    if head.ends_with(':') {
        return true;
    }
    let Some(attribute) = head.strip_suffix(['"', '\'']) else {
        return false;
    };
    let Some(attribute) = attribute.trim_end().strip_suffix('=') else {
        return false;
    };
    PAINTED
        .iter()
        .any(|name| attribute.trim_end().ends_with(name))
}

fn continues(text: &str, at: usize) -> bool {
    text.as_bytes().get(at).copied().is_some_and(is_word)
}

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
}
