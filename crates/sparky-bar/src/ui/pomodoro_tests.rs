use std::time::Duration;

use sparky_pomodoro::cycle::Phase;
use sparky_pomodoro::timer::Activity;

use super::pomodoro::{Face, Tint, face};

#[test]
fn parado_mostra_so_o_icone() {
    assert_eq!(
        face(Activity::Ready, Phase::Focus, Duration::from_secs(1500)),
        Face {
            tint: Tint::Plain,
            label: None,
            underline: false
        }
    );
}

#[test]
fn foco_rodando_mostra_os_minutos_na_cor_de_destaque() {
    assert_eq!(
        face(
            Activity::Running,
            Phase::Focus,
            Duration::from_secs(18 * 60 + 42)
        ),
        Face {
            tint: Tint::Focus,
            label: Some("18m".to_owned()),
            underline: true
        }
    );
}

#[test]
fn pausa_rodando_tem_cor_propria() {
    let face = face(Activity::Running, Phase::LongBreak, Duration::from_secs(45));
    assert_eq!(face.tint, Tint::Break);
    assert_eq!(face.label.as_deref(), Some("45s"));
    assert!(face.underline);
}

#[test]
fn pausado_mostra_o_tempo_apagado_sem_sublinhado() {
    assert_eq!(
        face(Activity::Paused, Phase::Focus, Duration::from_secs(600)),
        Face {
            tint: Tint::Paused,
            label: Some("10m".to_owned()),
            underline: false
        }
    );
}

#[test]
fn o_subtitulo_do_painel_segue_o_estado() {
    use super::pomodoro::status;
    assert_eq!(
        status(Activity::Ready, Phase::Focus),
        "pomodoro-status-ready"
    );
    assert_eq!(
        status(Activity::Running, Phase::Focus),
        "pomodoro-status-focus"
    );
    assert_eq!(
        status(Activity::Running, Phase::ShortBreak),
        "pomodoro-status-break"
    );
    assert_eq!(
        status(Activity::Paused, Phase::LongBreak),
        "pomodoro-status-paused"
    );
}
