pub mod appimage;
pub mod appimage_install;
pub mod applications;
pub mod desktop_entry;
pub mod icons;
pub mod origin;
pub mod programs;
pub mod tilde;
pub mod user_dirs;

#[cfg(test)]
mod appimage_install_tests;
#[cfg(test)]
mod appimage_tests;
#[cfg(test)]
mod applications_tests;
#[cfg(test)]
mod desktop_entry_tests;
#[cfg(test)]
mod desktop_launch_tests;
#[cfg(test)]
mod icons_lookup_tests;
#[cfg(test)]
mod icons_tests;
#[cfg(test)]
mod origin_tests;

pub use tilde::tilde;
pub use user_dirs::{UserDir, UserDirs};
