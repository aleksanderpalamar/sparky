pub mod gtk;
pub mod install;
pub mod qt;
mod template;

pub use install::{Targets, install, targets_from_env};

#[cfg(test)]
mod gtk_tests;
#[cfg(test)]
mod install_tests;
#[cfg(test)]
mod qt_tests;
#[cfg(test)]
mod template_tests;
