use std::io;

use sparky_icons::third_party_mode::ThirdParty;

use crate::domain::system::themes::{Catalog, Theme};

pub trait ThemeStore {
    fn load(&self) -> io::Result<Catalog>;
    fn apply(&self, theme: &Theme, third_party: ThirdParty) -> io::Result<()>;
    fn repaint_icons(&self, third_party: ThirdParty) -> io::Result<()>;
}
