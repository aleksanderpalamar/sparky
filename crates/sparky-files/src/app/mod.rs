pub mod archive;
mod background;
pub mod band;
pub mod batch;
#[cfg(test)]
mod bookmark_keys_tests;
#[cfg(test)]
mod bookmark_label_tests;
mod bookmark_menu;
#[cfg(test)]
mod bookmark_menu_tests;
mod bookmark_reorder;
pub mod bookmarks;
#[cfg(test)]
mod bookmarks_tests;
pub mod boot;
mod checksum;
pub mod chooser;
pub mod clipboard;
mod commands;
pub mod context;
mod details;
pub mod drop;
pub mod editing;
mod empty_trash;
pub mod events;
mod extract_destination;
mod extract_flow;
pub mod extraction;
mod files_helpers;
mod gallery;
mod handoff;
mod history;
pub mod job_list;
mod job_report;
pub mod jobs;
pub mod keys;
mod launch;
mod location;
pub mod message;
pub mod mode;
pub mod navigation;
pub mod open_file;
#[cfg(test)]
mod open_file_tests;
mod open_new;
pub mod open_with;
mod paste_content;
mod permissions;
pub mod popups;
mod preferences;
pub mod presentation;
pub mod previews;
mod properties;
mod recent;
mod removal;
mod reveal;
mod run_command;
pub mod scrollbar;
pub mod search;
mod search_scope;
mod services;
pub mod shell;
mod sidebar_navigation;
mod sort_memory;
pub mod sorting;
pub mod state;
pub mod tabs;
pub mod transfer;
pub mod trash;
mod typing;
mod undo;
pub mod update;
mod virtual_commands;
pub mod volumes;

#[cfg(test)]
mod batch_tests;
#[cfg(test)]
mod checksum_tests;
#[cfg(test)]
mod clipboard_files_tests;
#[cfg(test)]
mod clipboard_tests;
#[cfg(test)]
mod conflict_tests;
#[cfg(test)]
mod context_tests;
#[cfg(test)]
mod details_tests;
#[cfg(test)]
mod disk_trash_tests;
#[cfg(test)]
mod drop_tests;
#[cfg(test)]
mod empty_trash_tests;
#[cfg(test)]
mod extract_tests;
#[cfg(test)]
mod files_tests;
#[cfg(test)]
mod folder_change_tests;
#[cfg(test)]
mod gallery_tests;
#[cfg(test)]
mod handoff_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod initial_selection_tests;
#[cfg(test)]
mod jobs_tests;
#[cfg(test)]
mod keys_tests;
#[cfg(test)]
mod location_tests;
#[cfg(test)]
mod menu_actions_tests;
#[cfg(test)]
mod mtp_tests;
#[cfg(test)]
mod multiple_selection_tests;
#[cfg(test)]
mod navigation_keys_tests;
#[cfg(test)]
mod open_archive_tests;
#[cfg(test)]
mod open_new_tests;
#[cfg(test)]
mod open_with_tests;
#[cfg(test)]
mod operations_tests;
#[cfg(test)]
mod paste_content_tests;
#[cfg(test)]
mod permissions_tests;
#[cfg(test)]
mod preferences_tests;
#[cfg(test)]
mod presentation_tests;
#[cfg(test)]
mod previews_stamp_tests;
#[cfg(test)]
mod previews_tests;
#[cfg(test)]
mod properties_tests;
#[cfg(test)]
mod range_tests;
#[cfg(test)]
mod recent_tests;
#[cfg(test)]
mod removal_tests;
#[cfg(test)]
mod restore_toast_tests;
#[cfg(test)]
mod reveal_tests;
#[cfg(test)]
mod search_failure_tests;
#[cfg(test)]
mod search_scope_tests;
#[cfg(test)]
mod search_tests;
#[cfg(test)]
mod sidebar_tests;
#[cfg(test)]
mod sort_memory_tests;
#[cfg(test)]
mod sort_tests;
#[cfg(test)]
mod tabs_tests;
#[cfg(test)]
mod test_dialogs;
#[cfg(test)]
mod test_opener;
#[cfg(test)]
mod test_scene;
#[cfg(test)]
mod test_sources;
#[cfg(test)]
mod test_tasks;
#[cfg(test)]
mod trash_date_tests;
#[cfg(test)]
mod trash_sidebar_tests;
#[cfg(test)]
mod trash_tests;
#[cfg(test)]
mod typing_tests;
#[cfg(test)]
mod undo_tests;
#[cfg(test)]
mod volume_pending_tests;
#[cfg(test)]
mod volumes_tests;
#[cfg(test)]
mod zip_tests;
#[cfg(test)]
mod zoom_tests;

pub use launch::{run, serve};
