use sparky_ipc::{GlassArea, GlassRect, Toggle};

use crate::domain::app::Launch;

pub trait PinnedStore {
    fn load(&self) -> Result<Option<Vec<String>>, String>;
    fn save(&self, ids: &[String]) -> Result<(), String>;
}

pub trait Starter {
    fn start(&self, launch: &Launch) -> Result<(), String>;
}

pub trait GlassBoard {
    fn announce(&self, area: GlassArea);
}

pub trait Painter: Send + Sync {
    fn paint(&self) -> Result<(), String>;
}

pub trait Toggler {
    fn toggle(&self, windows: Vec<u64>, icon: GlassRect) -> Result<Toggle, String>;
}
