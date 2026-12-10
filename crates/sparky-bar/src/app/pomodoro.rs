use std::sync::Arc;
use std::time::Instant;

use sparky_pomodoro::cycle::Phase;
use sparky_pomodoro::settings::{Field, Settings, Step, Switch};
use sparky_pomodoro::store::SettingsStore;
use sparky_pomodoro::timer::{Finished, Pomodoro};

use crate::i18n;
use crate::ports::alarm::{Alarm, Ring};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Reset,
    Skip,
    Select(Phase),
    Adjust(Field, Step),
    Switch(Switch),
}

pub struct PomodoroState {
    pub timer: Pomodoro,
    pub moment: Instant,
    pub error: Option<String>,
    store: Option<Arc<dyn SettingsStore>>,
    alarm: Option<Arc<dyn Alarm>>,
}

impl Default for PomodoroState {
    fn default() -> Self {
        Self {
            timer: Pomodoro::new(Settings::default()),
            moment: Instant::now(),
            error: None,
            store: None,
            alarm: None,
        }
    }
}

impl PomodoroState {
    pub fn attach(&mut self, store: Arc<dyn SettingsStore>, alarm: Arc<dyn Alarm>) {
        match store.load() {
            Ok(Some(settings)) => self.timer.replace(settings),
            Ok(None) => {}
            Err(error) => self.error = Some(error),
        }
        self.store = Some(store);
        self.alarm = Some(alarm);
    }

    pub fn apply(&mut self, action: Action, now: Instant) {
        self.moment = now;
        match action {
            Action::Toggle => {
                if let Some(finished) = self.timer.toggle(now) {
                    self.announce(finished);
                }
            }
            Action::Reset => self.timer.reset(),
            Action::Skip => {
                self.timer.skip(now);
            }
            Action::Select(phase) => self.timer.select(phase),
            Action::Adjust(field, step) => {
                self.timer.adjust(field, step);
                self.save();
            }
            Action::Switch(switch) => {
                self.timer.switch(switch);
                self.save();
            }
        }
    }

    pub fn tick(&mut self, now: Instant) {
        self.moment = now;
        if let Some(finished) = self.timer.tick(now) {
            self.announce(finished);
        }
    }

    fn announce(&self, finished: Finished) {
        if let Some(alarm) = &self.alarm {
            alarm.ring(ring(finished, self.timer.settings().sound));
        }
    }

    fn save(&mut self) {
        let Some(store) = &self.store else {
            return;
        };
        self.error = store
            .save(&self.timer.settings())
            .err()
            .map(|reason| i18n::with("pomodoro-save-error", "reason", &reason));
    }
}

pub fn ring(finished: Finished, sound: bool) -> Ring {
    let title = match finished.ended {
        Phase::Focus => "pomodoro-focus-done",
        Phase::ShortBreak | Phase::LongBreak => "pomodoro-break-done",
    };
    let body = match finished.next {
        Phase::Focus => "pomodoro-next-focus",
        Phase::ShortBreak => "pomodoro-next-short",
        Phase::LongBreak => "pomodoro-next-long",
    };
    Ring {
        title: i18n::text(title),
        body: i18n::text(body),
        sound,
    }
}
