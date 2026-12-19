pub mod agent_engine;
#[cfg(test)]
mod agent_engine_tests;
pub mod agents;
pub mod audio;
pub mod bell;
pub mod bluetooth;
pub mod bluetooth_devices;
pub mod calendar;
pub mod clock;
pub mod indicator;
pub mod label;
pub mod monitor;
#[cfg(test)]
mod monitor_tests;
pub mod network;
pub mod panel;
pub mod pixmap;
pub mod power;
pub mod prompt;
pub mod quota_alert;
pub mod reveal;
pub mod secret;
pub mod slots;
pub mod telemetry;
pub mod tray;
pub mod tray_layout;

#[cfg(test)]
pub(crate) mod bell_support;
#[cfg(test)]
mod bell_tests;
#[cfg(test)]
mod indicator_tests;
#[cfg(test)]
mod quota_alert_tests;
#[cfg(test)]
mod reveal_tests;
#[cfg(test)]
mod tray_layout_tests;

#[cfg(test)]
mod panel_domain_tests;
#[cfg(test)]
mod power_tests;

#[cfg(test)]
mod bluetooth_devices_tests;
#[cfg(test)]
mod calendar_tests;
