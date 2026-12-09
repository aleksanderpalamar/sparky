use super::bell::{Face, face};
use crate::domain::bell::Bell;

#[test]
fn cada_estado_escolhe_o_icone_e_o_ponto() {
    assert_eq!(
        face(Bell::Normal),
        Face {
            name: "preferences-system-notifications-symbolic",
            dotted: false
        }
    );
    assert_eq!(
        face(Bell::Unread),
        Face {
            name: "preferences-system-notifications-symbolic",
            dotted: true
        }
    );
    assert_eq!(
        face(Bell::Silenced),
        Face {
            name: "notifications-disabled-symbolic",
            dotted: false
        }
    );
}
