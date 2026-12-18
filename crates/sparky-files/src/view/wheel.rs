use iced::mouse::ScrollDelta;

use crate::app::message::Message;
use crate::domain::zoom::Toward;

const LINES_PER_NOTCH: f32 = 3.0;
const PIXELS_PER_NOTCH: f32 = 15.0;

pub fn message(delta: ScrollDelta) -> Message {
    let (y, notches) = match delta {
        ScrollDelta::Lines { y, .. } => (y, y),
        ScrollDelta::Pixels { y, .. } => (y, y / PIXELS_PER_NOTCH),
    };
    Message::Wheel(-notches * LINES_PER_NOTCH, Toward::of(y))
}

#[cfg(test)]
mod tests {
    use iced::mouse::ScrollDelta;

    use super::message;
    use crate::app::message::Message;
    use crate::domain::zoom::Toward;

    fn linhas(delta: ScrollDelta) -> Option<(f32, Toward)> {
        match message(delta) {
            Message::Wheel(rows, toward) => Some((rows, toward)),
            _ => None,
        }
    }

    #[test]
    fn um_giro_da_rodinha_vale_tres_linhas_nos_dois_formatos() {
        assert_eq!(
            linhas(ScrollDelta::Lines { x: 0.0, y: -1.0 }),
            Some((3.0, Toward::Down))
        );
        assert_eq!(
            linhas(ScrollDelta::Pixels { x: 0.0, y: -15.0 }),
            Some((3.0, Toward::Down))
        );
        assert_eq!(
            linhas(ScrollDelta::Pixels { x: 0.0, y: 15.0 }),
            Some((-3.0, Toward::Up))
        );
    }

    #[test]
    fn movimento_pequeno_do_touchpad_mantem_a_direcao() {
        assert_eq!(
            linhas(ScrollDelta::Pixels { x: 0.0, y: 5.0 }),
            Some((-1.0, Toward::Up))
        );
        assert_eq!(
            linhas(ScrollDelta::Pixels { x: 5.0, y: 0.0 }).map(|(_, toward)| toward),
            Some(Toward::Still)
        );
    }
}
