pub mod actions;
pub mod boot;
pub mod change;
mod dock_icons;
pub mod events;
pub mod keys;
pub mod message;
mod network;
mod performance;
pub mod pickers;
mod power;
mod region;
mod screens;
pub mod state;
pub mod system;
pub mod themes;
pub mod update;

#[cfg(test)]
mod about_tests;
#[cfg(test)]
mod controls_tests;
#[cfg(test)]
mod datetime_tests;
#[cfg(test)]
mod dock_icons_tests;
#[cfg(test)]
mod login_wallpaper_tests;
#[cfg(test)]
mod media_tests;
#[cfg(test)]
mod network_tests;
#[cfg(test)]
mod network_view_tests;
#[cfg(test)]
mod performance_tests;
#[cfg(test)]
mod performance_view_tests;
#[cfg(test)]
mod power_tests;
#[cfg(test)]
mod region_tests;
#[cfg(test)]
mod reveal_tests;
#[cfg(test)]
mod screens_tests;
#[cfg(test)]
mod settings_tests;
#[cfg(test)]
mod system_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod text_probe;
#[cfg(test)]
mod themes_tests;
#[cfg(test)]
mod users_tests;

use iced::Size;

use crate::app::state::Settings;
use crate::view::{self, style};

pub fn run() -> iced::Result {
    iced::application(boot::boot, update::update, view::view)
        .title(view::title)
        .subscription(events::subscription)
        .default_font(sparky_ui::style::FONT)
        .theme(|settings: &Settings| settings.context.skin.theme())
        .style(sparky_ui::surface::transparent)
        .window(sparky_ui::window::settings(
            style::APPLICATION_ID,
            Size::new(style::WINDOW_WIDTH, style::WINDOW_HEIGHT),
        ))
        .run()
}
