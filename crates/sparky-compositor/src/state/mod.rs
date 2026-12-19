pub mod client;
pub mod listener;
pub mod protocols;

use std::ffi::OsString;
use std::sync::Arc;
use std::time::{Instant, SystemTime};

use smithay::desktop::{PopupManager, Space, Window};
use smithay::input::Seat;
use smithay::input::pointer::CursorImageStatus;
use smithay::reexports::calloop::{EventLoop, LoopHandle, LoopSignal, RegistrationToken};
use smithay::reexports::wayland_server::{Display, DisplayHandle};
use smithay::wayland::dmabuf::DmabufGlobal;
use smithay::xwayland::X11Wm;
use sparky_config::Config;
use sparky_tiling::Desktop;

use crate::backend::Backend;
use crate::bindings::Bindings;
use crate::config::{self, keyboard};
use crate::diagnostics::metrics::{Metrics, Phase};
use crate::idle::Idle;
use crate::ipc::server::IpcServer;
use crate::lock::Lock;
use crate::render::colors::BorderColors;
use crate::render::frames::Frames;
use crate::session::departure::Farewell;
use crate::state::protocols::Protocols;
use crate::tabs::lettering::Lettering;
use crate::tabs::paint::TabPaint;
use crate::wallpaper::Wallpaper;
use crate::windows::registry::Registry;

pub struct Sparky {
    pub image_capture: crate::image_capture::state::ImageCaptureState,
    pub color_management: crate::color_management::state::ColorManagementState,
    pub(crate) diagnostics: Arc<Metrics>,
    pub display_handle: DisplayHandle,
    pub loop_handle: LoopHandle<'static, Sparky>,
    pub loop_signal: LoopSignal,
    pub socket_name: OsString,
    pub start_time: Instant,
    pub protocols: Protocols,
    pub seat: Seat<Sparky>,
    pub space: Space<Window>,
    pub popups: PopupManager,
    pub popup_hold: Option<crate::popup_grab::PopupHold>,
    pub desktop: Desktop,
    pub windows: Registry<Window>,
    pub bindings: Bindings,
    pub suppressed_keys: Vec<u32>,
    pub frames: Frames,
    pub tab_paint: TabPaint,
    pub lettering: Lettering,
    pub lock: Lock,
    pub idle: Idle,
    pub wallpaper: Wallpaper,
    pub departure: Option<Farewell>,
    pub colors: BorderColors,
    pub backend: Backend,
    pub cursor_status: CursorImageStatus,
    pub dmabuf_global: Option<DmabufGlobal>,
    pub needs_render: bool,
    pub glass: crate::render::glass::areas::Areas,
    pub fades: crate::motion::fades::Fades,
    pub slides: crate::motion::slides::Slides,
    pub genies: crate::motion::genies::Genies,
    pub stacking: crate::layout::stacking::Stacking,
    pub pointer_stale: bool,
    pub xwm: Option<X11Wm>,
    pub x_display: Option<u32>,
    pub active_window: Option<Box<dyn crate::xwayland::active::ActiveWindow>>,
    pub initial_state: Option<Box<dyn crate::xwayland::initial::InitialState>>,
    pub unmanaged: Vec<Window>,
    pub ipc: Option<IpcServer>,
    pub xwayland_source: Option<RegistrationToken>,
    pub config: Config,
    pub config_stamp: Option<SystemTime>,
}

impl Sparky {
    pub fn new(
        event_loop: &mut EventLoop<'static, Sparky>,
        display: Display<Sparky>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::with_diagnostics(event_loop, display, Arc::new(Metrics::default()))
    }

    pub(crate) fn with_diagnostics(
        event_loop: &mut EventLoop<'static, Sparky>,
        display: Display<Sparky>,
        diagnostics: Arc<Metrics>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let display_handle = display.handle();
        let mut protocols = Protocols::new(&display_handle);
        let mut seat = protocols.seat.new_wl_seat(&display_handle, "seat0");
        let (config, config_stamp) = config::initial();
        let layout = config::keyboard_for(&config);
        let input = &config.input;
        seat.add_keyboard(
            keyboard::xkb_config(&layout),
            input.repeat_delay,
            input.repeat_rate,
        )?;
        seat.add_pointer();
        let loop_handle = event_loop.handle();
        let socket_name = listener::listen(display, &loop_handle)?;
        let wallpaper = Wallpaper::new(&loop_handle);
        let idle = Idle::new(&display_handle, loop_handle.clone());
        Ok(Self {
            image_capture: crate::image_capture::state::ImageCaptureState::default(),
            color_management: crate::color_management::state::ColorManagementState::default(),
            diagnostics,
            display_handle,
            loop_handle,
            loop_signal: event_loop.get_signal(),
            socket_name,
            start_time: Instant::now(),
            protocols,
            seat,
            space: Space::default(),
            popups: PopupManager::default(),
            popup_hold: None,
            desktop: Desktop::new(config.general.style()),
            windows: Registry::default(),
            bindings: config::bindings_for(&config),
            suppressed_keys: Vec::new(),
            frames: Frames::default(),
            tab_paint: TabPaint::default(),
            lettering: Lettering::default(),
            lock: Lock::default(),
            idle,
            wallpaper,
            departure: None,
            colors: BorderColors::from_palette(sparky_theme::current_palette()),
            backend: Backend::Starting,
            cursor_status: CursorImageStatus::default_named(),
            dmabuf_global: None,
            needs_render: true,
            glass: Default::default(),
            fades: Default::default(),
            slides: Default::default(),
            genies: Default::default(),
            stacking: Default::default(),
            pointer_stale: false,
            xwm: None,
            x_display: None,
            active_window: None,
            initial_state: None,
            unmanaged: Vec::new(),
            ipc: None,
            xwayland_source: None,
            config,
            config_stamp,
        })
    }

    pub fn after_dispatch(&mut self) {
        self.diagnostics.phase(Phase::Dispatch);
        if std::mem::take(&mut self.pointer_stale) {
            self.refresh_pointer();
        }
        let now = std::time::Instant::now();
        self.needs_render |=
            self.fades.animating(now) || self.slides.animating(now) || self.genies.animating(now);
        if std::mem::take(&mut self.needs_render) {
            self.image_capture.generation = self.image_capture.generation.wrapping_add(1);
            self.render_pending();
        }
        self.process_captures();
        self.broadcast_changes();
        self.space.refresh();
        self.popups.cleanup();
        self.refresh_color_management();
        if let Err(error) = self.display_handle.flush_clients() {
            tracing::warn!("falha ao enviar aos clientes: {error}");
        }
        self.diagnostics.heartbeat();
    }
}
