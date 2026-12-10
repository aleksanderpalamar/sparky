use std::time::Duration;

use crate::format::{clock, short};

#[test]
fn o_relogio_mostra_minutos_e_segundos() {
    assert_eq!(clock(Duration::from_secs(18 * 60 + 42)), "18:42");
    assert_eq!(clock(Duration::from_secs(5)), "00:05");
    assert_eq!(clock(Duration::from_secs(120 * 60)), "120:00");
}

#[test]
fn o_relogio_arredonda_a_fracao_para_cima() {
    assert_eq!(clock(Duration::from_millis(59_200)), "01:00");
}

#[test]
fn o_resumo_mostra_minutos_inteiros() {
    assert_eq!(short(Duration::from_secs(18 * 60 + 42)), "18m");
    assert_eq!(short(Duration::from_secs(60)), "1m");
}

#[test]
fn no_ultimo_minuto_o_resumo_mostra_segundos() {
    assert_eq!(short(Duration::from_secs(45)), "45s");
    assert_eq!(short(Duration::from_millis(400)), "1s");
    assert_eq!(short(Duration::ZERO), "0s");
}
