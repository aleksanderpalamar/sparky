pub mod client;
#[cfg(test)]
mod client_tests;
pub mod codec;
pub mod command;
#[cfg(test)]
mod command_tests;
pub mod error;
pub mod glass;
#[cfg(test)]
mod glass_tests;
pub mod info;
pub mod message;
#[cfg(test)]
mod message_tests;
pub mod minimize;
#[cfg(test)]
mod minimize_tests;
pub mod output;
pub mod socket;
pub mod window;
#[cfg(test)]
mod window_tests;

pub use client::{Client, Events};
pub use error::IpcError;
pub use glass::{GlassArea, GlassRect};
pub use info::{PROTOCOL, SessionInfo, SessionKind};
pub use message::{CaptureArea, Event, IdleHold, Reply, Request, SessionAction, WorkspaceInfo};
pub use minimize::Toggle;
pub use output::{Hdr, OutputInfo, Vrr};
pub use window::WindowInfo;
