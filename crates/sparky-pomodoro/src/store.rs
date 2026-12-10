use crate::settings::Settings;

pub trait SettingsStore: Send + Sync {
    fn load(&self) -> Result<Option<Settings>, String>;
    fn save(&self, settings: &Settings) -> Result<(), String>;
}
