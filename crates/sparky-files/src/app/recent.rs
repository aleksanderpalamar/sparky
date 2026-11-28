use crate::app::state::Files;
use crate::domain::sidebar_location::{SidebarLocation, SidebarTarget};
use crate::i18n;

impl Files {
    pub fn forget_recent(&mut self, index: usize) {
        let Some(SidebarTarget::Local(path)) = self
            .sidebar_items
            .get(index)
            .map(|item| item.target.clone())
        else {
            return;
        };
        match self
            .services
            .sidebar
            .forget_recent(std::slice::from_ref(&path))
        {
            Ok(()) => {
                self.refresh();
                self.inform(i18n::text("recent-forgotten"));
            }
            Err(error) => self.fail(error),
        }
    }

    pub fn clear_recent(&mut self) {
        match self.services.sidebar.clear_recent() {
            Ok(()) => {
                self.open_sidebar(SidebarLocation::Recent);
                self.inform(i18n::text("recent-cleared"));
            }
            Err(error) => self.fail(error),
        }
    }
}
