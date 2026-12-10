use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sparky_pomodoro::settings::{Field, Settings, Step, Switch};
use sparky_pomodoro::store::SettingsStore;
use sparky_pomodoro::timer::Activity;

use super::message::Message;
use super::pomodoro::{Action, PomodoroState};
use super::tray_test_support::{bar, messages};
use super::update::update;
use crate::domain::panel::PanelKind;
use crate::ports::alarm::{Alarm, Ring};

#[derive(Default)]
struct Store {
    saved: Mutex<Option<Settings>>,
    stored: Option<Settings>,
    broken: bool,
}

impl SettingsStore for Store {
    fn load(&self) -> Result<Option<Settings>, String> {
        Ok(self.stored)
    }

    fn save(&self, settings: &Settings) -> Result<(), String> {
        if self.broken {
            return Err("disco cheio".to_owned());
        }
        *self.saved.lock().unwrap_or_else(|e| e.into_inner()) = Some(*settings);
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Bell {
    rings: Mutex<Vec<Ring>>,
}

impl Alarm for Bell {
    fn ring(&self, ring: Ring) {
        self.rings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(ring);
    }
}

fn ligado(store: Store) -> (PomodoroState, Arc<Store>, Arc<Bell>) {
    let store = Arc::new(store);
    let bell = Arc::new(Bell::default());
    let mut state = PomodoroState::default();
    state.attach(store.clone(), bell.clone());
    (state, store, bell)
}

fn minutos(m: u64) -> Duration {
    Duration::from_secs(m * 60)
}

#[test]
fn iniciar_pelo_painel_comeca_a_contar() {
    let mut bar = bar();
    let _ = update(&mut bar, Message::Pomodoro(Action::Toggle));
    assert_eq!(bar.pomodoro.timer.activity(), Activity::Running);
}

#[test]
fn o_applet_abre_o_painel_do_pomodoro_no_centro() {
    let mut bar = bar();
    let output = messages(update(&mut bar, Message::Panel(PanelKind::Pomodoro)));
    assert!(output.iter().any(|message| matches!(message,
        Message::NewLayerShell { settings, .. }
            if settings.anchor == iced_layershell::reexport::Anchor::Top
    )));
    assert_eq!(
        bar.panels.open.map(|open| open.kind),
        Some(PanelKind::Pomodoro)
    );
}

#[test]
fn ao_ligar_carrega_as_configuracoes_salvas() {
    let salvas = Settings {
        focus: 50,
        ..Settings::default()
    };
    let (state, _, _) = ligado(Store {
        stored: Some(salvas),
        ..Store::default()
    });
    assert_eq!(state.timer.settings(), salvas);
    assert_eq!(state.timer.remaining(Instant::now()), minutos(50));
}

#[test]
fn ajustar_e_alternar_salvam_as_configuracoes() {
    let (mut state, store, _) = ligado(Store::default());
    let agora = Instant::now();
    state.apply(Action::Adjust(Field::Focus, Step::More), agora);
    state.apply(Action::Switch(Switch::AutoBreaks), agora);
    let salvas = *store.saved.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!(salvas.map(|s| (s.focus, s.auto_breaks)), Some((26, true)));
}

#[test]
fn erro_ao_salvar_fica_visivel() {
    let (mut state, _, _) = ligado(Store {
        broken: true,
        ..Store::default()
    });
    state.apply(Action::Adjust(Field::Cycles, Step::Less), Instant::now());
    assert!(
        state
            .error
            .as_deref()
            .is_some_and(|e| e.contains("disco cheio"))
    );
}

#[test]
fn fim_do_foco_toca_o_alarme_com_som() {
    let (mut state, _, bell) = ligado(Store::default());
    let inicio = Instant::now();
    state.apply(Action::Toggle, inicio);
    state.tick(inicio + minutos(25));
    let rings = bell.rings.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(
        rings,
        vec![Ring {
            title: "Foco concluído".to_owned(),
            body: "Hora da pausa curta.".to_owned(),
            sound: true,
        }]
    );
}

#[test]
fn sem_som_o_alarme_so_avisa() {
    let semsom = Settings::default().toggled(Switch::Sound);
    let (mut state, _, bell) = ligado(Store {
        stored: Some(semsom),
        ..Store::default()
    });
    let inicio = Instant::now();
    state.apply(Action::Toggle, inicio);
    state.tick(inicio + minutos(25));
    let rings = bell.rings.lock().unwrap_or_else(|e| e.into_inner()).clone();
    assert_eq!(
        rings.iter().map(|r| r.sound).collect::<Vec<_>>(),
        vec![false]
    );
}

#[test]
fn pular_nao_toca_o_alarme() {
    let (mut state, _, bell) = ligado(Store::default());
    state.apply(Action::Skip, Instant::now());
    assert!(
        bell.rings
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .is_empty()
    );
}

#[test]
fn pausar_depois_do_fim_toca_o_alarme() {
    let curto = Settings {
        focus: 1,
        ..Settings::default()
    };
    let (mut state, _, bell) = ligado(Store {
        stored: Some(curto),
        ..Store::default()
    });
    let inicio = Instant::now();
    state.apply(Action::Toggle, inicio);
    state.apply(Action::Toggle, inicio + Duration::from_millis(60_100));
    assert_eq!(
        bell.rings.lock().unwrap_or_else(|e| e.into_inner()).len(),
        1
    );
}
