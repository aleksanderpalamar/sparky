pub mod agents;
pub mod alarm;
pub mod bluetooth;
pub mod bluez_control;
pub mod bluez_objects;
pub mod icons;
pub mod network;
pub mod prompts;
pub mod pulse;
pub mod telemetry;
pub mod tray_commands;
pub mod tray_events;

#[cfg(test)]
mod bluez_duplicates_tests;
#[cfg(test)]
mod bluez_fixtures;
#[cfg(test)]
mod bluez_objects_tests;
#[cfg(test)]
mod tray_events_tests;

#[cfg(test)]
mod prompts_tests;

#[cfg(test)]
pub(crate) mod test_bus;
