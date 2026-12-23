pub const KEYRING: &str = "sparky-keyring";
pub const POLKIT: &str = "polkit-sparky";
pub const LOCKD: &str = "sparky-lockd";
pub const BAR: &str = "sparky-bar";
pub const NOTIFICATIONS: &str = "sparky-notifications";
pub const DOCK: &str = "sparky-dock";
pub const ICONS: &str = "sparky-icons";
pub const TOOLKIT: &str = "sparky-toolkit";

pub fn components(installed: impl Fn(&str) -> bool) -> Vec<String> {
    [KEYRING, POLKIT, LOCKD, NOTIFICATIONS, BAR, DOCK]
        .into_iter()
        .filter(|program| installed(program))
        .map(str::to_owned)
        .collect()
}

pub fn preparation(installed: impl Fn(&str) -> bool) -> Vec<String> {
    [ICONS, TOOLKIT]
        .into_iter()
        .filter(|program| installed(program))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        BAR, DOCK, ICONS, KEYRING, LOCKD, NOTIFICATIONS, POLKIT, TOOLKIT, components, preparation,
    };

    #[test]
    fn o_tema_dos_apps_gtk_e_qt_e_gerado_depois_dos_icones() {
        assert_eq!(preparation(|_| true), vec![ICONS, TOOLKIT]);
        assert_eq!(preparation(|program| program == TOOLKIT), vec![TOOLKIT]);
        assert!(!components(|_| true).contains(&TOOLKIT.to_owned()));
    }

    #[test]
    fn os_icones_sao_gerados_antes_dos_componentes_quando_instalados() {
        assert_eq!(preparation(|program| program == ICONS), vec![ICONS]);
        assert!(preparation(|_| false).is_empty());
        assert!(!components(|_| true).contains(&ICONS.to_owned()));
    }

    #[test]
    fn o_chaveiro_e_o_agente_proprio_sobem_antes_dos_aplicativos() {
        let installed = [KEYRING, POLKIT, LOCKD, NOTIFICATIONS, BAR, DOCK];
        assert_eq!(
            components(|program| installed.contains(&program)),
            installed
        );
    }

    #[test]
    fn agentes_externos_nao_sao_iniciados() {
        let installed = ["polkit-gnome", "lxpolkit", "polkit-mate", "mako"];
        assert!(components(|program| installed.contains(&program)).is_empty());
    }

    #[test]
    fn o_que_nao_esta_instalado_fica_de_fora() {
        assert!(components(|_| false).is_empty());
        assert_eq!(components(|program| program == BAR), vec![BAR]);
        assert_eq!(components(|program| program == POLKIT), vec![POLKIT]);
        assert_eq!(components(|program| program == DOCK), vec![DOCK]);
    }
}
