use std::time::{Duration, Instant};

use crate::cycle::{Cycle, Phase};
use crate::settings::{Field, Settings, Step, Switch};
use crate::timer::{Activity, Finished, Pomodoro};

fn minutos(m: u64) -> Duration {
    Duration::from_secs(m * 60)
}

fn rodando(inicio: Instant) -> Pomodoro {
    let mut pomodoro = Pomodoro::new(Settings::default());
    pomodoro.toggle(inicio);
    pomodoro
}

#[test]
fn nasce_pronto_com_o_foco_inteiro() {
    let pomodoro = Pomodoro::new(Settings::default());
    let agora = Instant::now();
    assert_eq!(pomodoro.activity(), Activity::Ready);
    assert_eq!(pomodoro.cycle(), Cycle::first());
    assert_eq!(pomodoro.remaining(agora), minutos(25));
    assert_eq!(pomodoro.progress(agora), 0.0);
}

#[test]
fn iniciar_conta_o_tempo() {
    let inicio = Instant::now();
    let pomodoro = rodando(inicio);
    assert_eq!(pomodoro.activity(), Activity::Running);
    assert_eq!(pomodoro.remaining(inicio + minutos(5)), minutos(20));
    assert_eq!(pomodoro.progress(inicio + minutos(5)), 0.2);
}

#[test]
fn pausar_congela_e_continuar_retoma() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    pomodoro.toggle(inicio + minutos(5));
    assert_eq!(pomodoro.activity(), Activity::Paused);
    assert_eq!(pomodoro.remaining(inicio + minutos(30)), minutos(20));
    pomodoro.toggle(inicio + minutos(30));
    assert_eq!(pomodoro.remaining(inicio + minutos(31)), minutos(19));
}

#[test]
fn reiniciar_volta_a_fase_inteira_parada() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    pomodoro.reset();
    assert_eq!(pomodoro.activity(), Activity::Ready);
    assert_eq!(pomodoro.remaining(inicio + minutos(9)), minutos(25));
}

#[test]
fn ao_acabar_o_foco_espera_a_pausa_curta() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    assert_eq!(pomodoro.tick(inicio + minutos(24)), None);
    let fim = pomodoro.tick(inicio + minutos(25));
    assert_eq!(
        fim,
        Some(Finished {
            ended: Phase::Focus,
            next: Phase::ShortBreak,
            started: false,
        })
    );
    assert_eq!(pomodoro.activity(), Activity::Ready);
    assert_eq!(pomodoro.remaining(inicio + minutos(40)), minutos(5));
}

#[test]
fn com_pausas_automaticas_a_pausa_conta_desde_o_fim_do_foco() {
    let inicio = Instant::now();
    let mut pomodoro = Pomodoro::new(Settings::default().toggled(Switch::AutoBreaks));
    pomodoro.toggle(inicio);
    let fim = pomodoro.tick(inicio + minutos(26));
    assert_eq!(fim.map(|fim| fim.started), Some(true));
    assert_eq!(pomodoro.activity(), Activity::Running);
    assert_eq!(pomodoro.remaining(inicio + minutos(27)), minutos(3));
}

#[test]
fn pausas_automaticas_nao_iniciam_o_foco_seguinte() {
    let inicio = Instant::now();
    let mut pomodoro = Pomodoro::new(Settings::default().toggled(Switch::AutoBreaks));
    pomodoro.toggle(inicio);
    pomodoro.tick(inicio + minutos(25));
    let fim = pomodoro.tick(inicio + minutos(30));
    assert_eq!(
        fim.map(|fim| (fim.next, fim.started)),
        Some((Phase::Focus, false))
    );
    assert_eq!(pomodoro.cycle().round, 2);
}

#[test]
fn pular_avanca_sem_esperar() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    let fim = pomodoro.skip(inicio + minutos(3));
    assert_eq!(fim.ended, Phase::Focus);
    assert_eq!(pomodoro.cycle().phase, Phase::ShortBreak);
    assert_eq!(pomodoro.activity(), Activity::Ready);
}

#[test]
fn escolher_a_fase_para_e_carrega_a_duracao_dela() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    pomodoro.select(Phase::LongBreak);
    assert_eq!(pomodoro.activity(), Activity::Ready);
    assert_eq!(pomodoro.cycle().phase, Phase::LongBreak);
    assert_eq!(pomodoro.remaining(inicio), minutos(15));
}

#[test]
fn ajustar_parado_atualiza_a_fase_atual() {
    let mut pomodoro = Pomodoro::new(Settings::default());
    pomodoro.adjust(Field::Focus, Step::More);
    assert_eq!(pomodoro.remaining(Instant::now()), minutos(26));
}

#[test]
fn ajustar_rodando_vale_so_para_a_proxima_vez() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    pomodoro.adjust(Field::Focus, Step::More);
    assert_eq!(pomodoro.remaining(inicio + minutos(5)), minutos(20));
    assert_eq!(pomodoro.settings().focus, 26);
}

#[test]
fn trocar_as_configuracoes_parado_recarrega_a_fase() {
    let mut pomodoro = Pomodoro::new(Settings::default());
    pomodoro.replace(Settings {
        focus: 50,
        cycles: 1,
        ..Settings::default()
    });
    assert_eq!(pomodoro.remaining(Instant::now()), minutos(50));
    assert_eq!(pomodoro.cycle().round, 1);
}

#[test]
fn mudar_a_duracao_rodando_nao_muda_o_progresso_da_sessao_atual() {
    let inicio = Instant::now();
    let mut pomodoro = rodando(inicio);
    pomodoro.replace(Settings {
        focus: 5,
        ..Settings::default()
    });
    assert_eq!(pomodoro.progress(inicio + minutos(5)), 0.2);
    pomodoro.reset();
    assert_eq!(pomodoro.remaining(inicio), minutos(5));
}

#[test]
fn pausar_depois_do_fim_conclui_a_fase_em_vez_de_congelar_em_zero() {
    let inicio = Instant::now();
    let mut pomodoro = Pomodoro::new(Settings {
        focus: 1,
        ..Settings::default()
    });
    pomodoro.toggle(inicio);
    assert_eq!(pomodoro.tick(inicio + Duration::from_millis(59_500)), None);
    let fim = pomodoro.toggle(inicio + Duration::from_millis(60_100));
    assert_eq!(fim.map(|fim| fim.ended), Some(Phase::Focus));
    assert_eq!(pomodoro.cycle().phase, Phase::ShortBreak);
    assert_eq!(pomodoro.activity(), Activity::Ready);
}
