use std::sync::Arc;

use iced::window;

use crate::domain::tray::{Tray, TrayChange, TrayIcon};
use crate::ports::tray::TrayCommands;

#[derive(Debug, Clone)]
pub struct TrayClient(pub Arc<dyn TrayCommands>);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenMenu {
    pub window: window::Id,
    pub address: String,
}

#[derive(Debug, Default)]
pub struct TrayState {
    pub drawers: super::drawers::Drawers,
    tray: Tray,
    client: Option<TrayClient>,
    menu: Option<OpenMenu>,
    icon_theme: Option<String>,
}

impl TrayState {
    pub fn tray(&self) -> &Tray {
        &self.tray
    }

    pub fn apply(&mut self, change: TrayChange) -> Option<OpenMenu> {
        self.tray.apply(change);
        if crate::domain::tray_layout::groups(self.tray.items())
            .drawer
            .is_empty()
        {
            self.drawers.clear();
        }
        let invalid = self.menu.as_ref().is_some_and(|menu| {
            self.tray.item(&menu.address).is_none_or(|item| {
                item.menu.is_empty() || item.status == crate::domain::indicator::Status::Passive
            })
        });
        match invalid {
            true => self.close_menu(),
            false => None,
        }
    }

    pub fn follow_icon_theme(&mut self, name: &str, paint: impl Fn(&TrayIcon) -> TrayIcon) {
        let Some(previous) = self.icon_theme.replace(name.to_owned()) else {
            return;
        };
        if previous != name {
            self.tray.repaint(paint);
        }
    }

    pub fn client(&self) -> Option<TrayClient> {
        self.client.clone()
    }

    pub fn connect(&mut self, client: TrayClient) {
        self.client = Some(client);
    }

    pub fn menu(&self) -> Option<&OpenMenu> {
        self.menu.as_ref()
    }

    pub fn open_menu(&mut self, menu: OpenMenu) -> Option<OpenMenu> {
        self.menu.replace(menu)
    }

    pub fn close_menu(&mut self) -> Option<OpenMenu> {
        self.drawers.release(std::time::Instant::now());
        self.menu.take()
    }
}

#[cfg(test)]
mod tests {
    use super::{OpenMenu, TrayState};
    use crate::domain::tray::{PrimaryAction, TrayChange, TrayIcon, TrayItem};
    use iced::window;

    fn item(address: &str) -> TrayItem {
        TrayItem {
            address: address.to_owned(),
            title: String::new(),
            icon: TrayIcon::Missing,
            role: crate::domain::indicator::Role::Application,
            status: crate::domain::indicator::Status::Active,
            primary_action: PrimaryAction::Activate,
            menu_path: None,
            menu: Vec::new(),
        }
    }

    #[test]
    fn abrir_outro_menu_devolve_o_anterior_para_fechar() {
        let mut state = TrayState::default();
        let primeiro = OpenMenu {
            window: window::Id::unique(),
            address: ":1.1".to_owned(),
        };
        assert_eq!(state.open_menu(primeiro.clone()), None);
        let segundo = OpenMenu {
            window: window::Id::unique(),
            address: ":1.2".to_owned(),
        };
        assert_eq!(state.open_menu(segundo), Some(primeiro));
    }

    #[test]
    fn o_item_que_sai_leva_o_menu_junto() {
        let mut state = TrayState::default();
        state.apply(TrayChange::Added(item(":1.1")));
        state.open_menu(OpenMenu {
            window: window::Id::unique(),
            address: ":1.1".to_owned(),
        });
        state.apply(TrayChange::Removed(":1.1".to_owned()));
        assert_eq!(state.menu(), None);
        assert!(state.tray().items().is_empty());
    }

    #[test]
    fn so_repinta_quando_o_tema_de_icones_muda() {
        let mut state = TrayState::default();
        state.apply(TrayChange::Added(item(":1.1")));
        let novo = TrayIcon::File("/Sparky/novo.svg".into());
        state.follow_icon_theme("Yaru", |_| novo.clone());
        assert_eq!(state.tray().items()[0].icon, TrayIcon::Missing);
        state.follow_icon_theme("Yaru", |_| novo.clone());
        assert_eq!(state.tray().items()[0].icon, TrayIcon::Missing);
        state.follow_icon_theme("Sparky", |_| novo.clone());
        assert_eq!(state.tray().items()[0].icon, novo);
    }
}
