use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::brain::Brain;
use super::compositor::Windows;
use super::conduct::Orchestra;
use super::forgetting::Forgetting;
use super::herald::Herald;
use super::notify::notify;
use super::obs_guide::{Guide, Spawn, allowed};
use super::service::Service;
use super::spending::Spending;
use super::worker::Worker;
use crate::application::{Budget, Fault, Footprint, Link, Observer};
use crate::domain::ServiceState;
use crate::platform::DesktopNotifier;
use crate::ports::{Executor, Files, Storage};
use crate::telemetry::cadence::interval;

struct Sampler<F, S, E, L> {
    started: Instant,
    observer: Observer<F>,
    brain: Brain<S>,
    orchestra: Orchestra<E, L>,
    windows: Windows,
    service: Arc<Mutex<Service>>,
    spending: Spending,
    herald: Herald<DesktopNotifier>,
    forgetting: Arc<Forgetting>,
    guide: Guide<Spawn>,
}

pub fn sample_forever<F, S, E, L>(
    observer: Observer<F>,
    brain: Brain<S>,
    orchestra: Orchestra<E, L>,
    windows: Windows,
    service: Arc<Mutex<Service>>,
    forgetting: Arc<Forgetting>,
) -> Worker<bool>
where
    F: Files + Send + 'static,
    S: Storage + Send + 'static,
    E: Executor + Send + 'static,
    L: Storage + Send + 'static,
{
    lock(&service).learned(brain.validity());
    let spending = Spending::start(observer.files());
    let sampler = Sampler {
        started: Instant::now(),
        observer,
        brain,
        orchestra,
        windows,
        service,
        spending,
        herald: Herald::new(DesktopNotifier {
            application: crate::i18n::text("notice-app"),
        }),
        forgetting,
        guide: Guide::new(Spawn),
    };
    Worker::spawn(sampler, Sampler::step, Sampler::finish)
}

fn lock(service: &Mutex<Service>) -> MutexGuard<'_, Service> {
    service.lock().unwrap_or_else(PoisonError::into_inner)
}

impl<F: Files, S: Storage, E: Executor, L: Storage> Sampler<F, S, E, L> {
    fn step(&mut self) -> Duration {
        self.forget_if_asked();
        let current = self.windows.snapshot();
        let link = match current.is_some() {
            true => Link::Available,
            false => Link::Lost,
        };
        let observation = self.observer.observe(Instant::now(), current);
        self.guide
            .consider(observation.capture, Instant::now(), allowed);
        let insights = self
            .brain
            .insights(self.started.elapsed().as_secs_f64(), &observation);
        let (training, authority) = {
            let mut service = lock(&self.service);
            service.observe(observation.activities, link, insights);
            self.orchestra.protect(service.protected());
            (service.training(), service.state().authority())
        };
        self.orchestra.tick(
            self.observer.files(),
            &observation,
            authority,
            self.started.elapsed().as_secs(),
        );
        self.publish();
        let active = self.brain.train(training, self.started.elapsed().as_secs());
        let spent = self
            .spending
            .check(self.observer.files(), observation.activities.is_sensitive());
        let pause = settle(lock(&self.service), spent, &self.brain, active);
        notify("WATCHDOG=1");
        pause
    }

    fn forget_if_asked(&mut self) {
        if !self.forgetting.take() {
            return;
        }
        let removed = self.brain.forget();
        if let Err(error) = &removed {
            eprintln!("sparky-resources: conhecimento não apagado: {error}");
        }
        self.forgetting.finish(removed.is_ok());
    }

    fn publish(&mut self) {
        let mut service = lock(&self.service);
        let conductor = &self.orchestra.conductor;
        let decisions = conductor.decisions();
        self.herald
            .hear(&decisions, conductor.recorded(), service.notifying());
        service.decided(decisions);
        service.shielded(self.orchestra.guarded(), conductor.adjusting());
        match conductor.unconfirmed() {
            true => service.failed(Fault::RestoreUnconfirmed),
            false => service.restored(),
        }
    }

    fn finish(mut self) -> bool {
        self.orchestra.conductor.shutdown()
    }
}

fn settle<S: Storage>(
    mut service: MutexGuard<Service>,
    spent: Option<(Budget, Footprint)>,
    brain: &Brain<S>,
    active: bool,
) -> Duration {
    service.set_training_active(active);
    service.learned(brain.validity());
    service.progressed(brain.progress());
    if let Some((budget, footprint)) = spent {
        service.spending(budget);
        service.measured(footprint);
    }
    let pause = interval(service.activities());
    match service.state() {
        ServiceState::Degraded => pause * 2,
        _ => pause,
    }
}
