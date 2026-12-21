pub mod app_icons;
mod app_launch;
#[cfg(test)]
mod app_launch_tests;
pub mod archive;
pub mod bookmark_file;
#[cfg(test)]
mod bookmark_file_tests;
pub mod checksum;
pub mod clipboard;
pub mod clipboard_request;
pub mod clipboard_server;
#[cfg(test)]
mod clipboard_tests;
pub mod compositor_drag;
pub mod disk_trash;
#[cfg(test)]
mod disk_trash_tests;
pub mod executable;
#[cfg(test)]
mod executable_tests;
pub mod extract;
mod extract_output;
mod extract_pace;
#[cfg(test)]
mod extract_password_tests;
#[cfg(test)]
mod extract_pause_tests;
#[cfg(test)]
mod extract_tests;
pub mod file_lock;
pub mod file_manager1;
#[cfg(test)]
mod file_manager1_tests;
pub mod finder;
#[cfg(test)]
mod finder_tests;
pub mod gio_listing;
#[cfg(test)]
mod gio_listing_tests;
pub mod habit_file;
#[cfg(test)]
mod habit_file_tests;
pub mod home_trash;
pub mod icons;
pub mod local_disk;
pub mod measure;
#[cfg(test)]
mod measure_tests;
mod passphrase;
pub mod permissions;
pub mod portal;
pub mod preference_file;
#[cfg(test)]
mod preference_file_tests;
mod recent_forget;
#[cfg(test)]
mod recent_forget_tests;
mod sidebar_network;
mod sidebar_recent;
pub mod sidebar_source;
#[cfg(test)]
mod sidebar_source_tests;
pub mod sort_file;
#[cfg(test)]
mod sort_file_tests;
pub mod staged;
#[cfg(test)]
mod staged_tests;
pub mod thumbnail;
pub mod thumbnail_cache;
#[cfg(test)]
mod thumbnail_cache_tests;
pub mod thumbnail_png;
pub mod transfer;
#[cfg(test)]
mod transfer_tests;
mod trash_files;
pub mod tree;
#[cfg(test)]
mod tree_tests;
pub mod watch;
#[cfg(test)]
mod watch_tests;
pub mod xdg_open;
#[cfg(test)]
mod zip_collision_tests;
mod zip_encryption;

#[cfg(test)]
mod home_trash_tests;
#[cfg(test)]
mod local_disk_tests;
#[cfg(test)]
mod special_file_tests;
#[cfg(test)]
mod test_bus;
