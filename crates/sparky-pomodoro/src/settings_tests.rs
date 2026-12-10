use std::time::Duration;

use crate::cycle::Phase;
use crate::settings::{Field, Settings, Step, Switch};

#[test]
fn comeca_com_o_pomodoro_classico() {
    let settings = Settings::default();
    assert_eq!(settings.value(Field::Focus), 25);
    assert_eq!(settings.value(Field::ShortBreak), 5);
    assert_eq!(settings.value(Field::LongBreak), 15);
    assert_eq!(settings.value(Field::Cycles), 4);
    assert!(!settings.enabled(Switch::AutoBreaks));
    assert!(settings.enabled(Switch::Sound));
}

#[test]
fn cada_fase_dura_os_minutos_configurados() {
    let settings = Settings::default();
    assert_eq!(
        settings.duration(Phase::Focus),
        Duration::from_secs(25 * 60)
    );
    assert_eq!(
        settings.duration(Phase::ShortBreak),
        Duration::from_secs(5 * 60)
    );
    assert_eq!(
        settings.duration(Phase::LongBreak),
        Duration::from_secs(15 * 60)
    );
}

#[test]
fn ajustar_soma_ou_tira_um() {
    let settings = Settings::default()
        .adjusted(Field::Focus, Step::More)
        .adjusted(Field::Cycles, Step::Less);
    assert_eq!(settings.value(Field::Focus), 26);
    assert_eq!(settings.value(Field::Cycles), 3);
}

#[test]
fn ajustar_respeita_os_limites() {
    let mut settings = Settings::default();
    for _ in 0..200 {
        settings = settings
            .adjusted(Field::ShortBreak, Step::Less)
            .adjusted(Field::Cycles, Step::More);
    }
    assert_eq!(settings.value(Field::ShortBreak), 1);
    assert_eq!(settings.value(Field::Cycles), 12);
}

#[test]
fn valores_fora_dos_limites_sao_trazidos_para_dentro() {
    let settings = Settings {
        focus: 0,
        short_break: 99,
        long_break: 200,
        cycles: 0,
        auto_breaks: true,
        sound: false,
    }
    .clamped();
    assert_eq!(settings.value(Field::Focus), 1);
    assert_eq!(settings.value(Field::ShortBreak), 30);
    assert_eq!(settings.value(Field::LongBreak), 60);
    assert_eq!(settings.value(Field::Cycles), 1);
}

#[test]
fn alternar_inverte_so_a_opcao_escolhida() {
    let settings = Settings::default().toggled(Switch::AutoBreaks);
    assert!(settings.enabled(Switch::AutoBreaks));
    assert!(settings.enabled(Switch::Sound));
}
