use iced::widget::Space;
use iced::{Color, Length, Point, Size, mouse};
use sparky_theme::Skin;

use super::center_test_support::exercise;
use super::underline::underlined;
use crate::app::message::Message;

const TAMANHO: Size = Size::new(26.0, 26.0);

fn linhas_pintadas(color: Option<Color>) -> Vec<usize> {
    let corpo = Space::new().width(Length::Fill).height(Length::Fill);
    let view = underlined::<Message>(corpo, color);
    let (pixels, _) = exercise(
        view,
        Skin::default(),
        TAMANHO,
        Point::new(5.0, 5.0),
        mouse::Button::Left,
    );
    pixels
        .chunks_exact(26 * 4)
        .enumerate()
        .filter(|(_, linha)| linha.chunks_exact(4).all(|pixel| pixel[3] != 0))
        .map(|(indice, _)| indice)
        .collect()
}

#[test]
fn o_traco_ocupa_os_dois_ultimos_pixels_so_quando_aberto() {
    assert_eq!(linhas_pintadas(Some(Color::WHITE)), [24, 25]);
    assert!(linhas_pintadas(None).is_empty());
}
