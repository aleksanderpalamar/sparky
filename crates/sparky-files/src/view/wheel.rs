use iced::mouse::ScrollDelta;
use sparky_ui::wheel;

use crate::app::message::Message;
use crate::domain::zoom::Toward;

pub fn message(delta: ScrollDelta, row_height: f32) -> Message {
    let y = match delta {
        ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. } => y,
    };
    Message::Wheel(wheel::rows(delta, row_height), Toward::of(y))
}

#[cfg(test)]
mod tests {
    use iced::mouse::ScrollDelta;

    use super::message;
    use crate::app::message::Message;
    use crate::domain::zoom::Toward;

    #[test]
    fn movimento_pequeno_do_touchpad_mantem_a_direcao() {
        let pouco = message(ScrollDelta::Pixels { x: 0.0, y: 10.0 }, 124.0);
        assert!(matches!(pouco, Message::Wheel(0, Toward::Up)));
        let baixo = message(ScrollDelta::Pixels { x: 0.0, y: -3.0 }, 32.0);
        assert!(matches!(baixo, Message::Wheel(0, Toward::Down)));
        let degrau = message(ScrollDelta::Lines { x: 0.0, y: -1.0 }, 32.0);
        assert!(matches!(degrau, Message::Wheel(3, Toward::Down)));
        let parado = message(ScrollDelta::Pixels { x: 5.0, y: 0.0 }, 32.0);
        assert!(matches!(parado, Message::Wheel(0, Toward::Still)));
    }
}
