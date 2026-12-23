use sparky_tiling::{Opening, Style, WindowId};

const FLOATING_APPS: [&str; 7] = [
    "sparky-settings",
    "sparky-file-chooser",
    "sparky-shot",
    "org.pulseaudio.pavucontrol",
    "nm-connection-editor",
    "blueman-manager",
    "xdg-desktop-portal-gtk",
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Traits {
    pub app_id: String,
    pub dialog: bool,
    pub parent: Option<WindowId>,
    pub size: (i32, i32),
    pub min_size: (i32, i32),
    pub max_size: (i32, i32),
}

pub fn opening(traits: &Traits, style: Style, border: i32) -> Opening {
    if traits.dialog {
        return dialog(traits, style, border);
    }
    if fixed_size(traits) {
        let (width, height) = traits.min_size;
        return Opening::Floating(width + 2 * border, height + 2 * border);
    }
    let floating = FLOATING_APPS.contains(&traits.app_id.as_str());
    match floating {
        true => Opening::Floating(style.float_size.0, style.float_size.1),
        false => Opening::Tiled,
    }
}

fn dialog(traits: &Traits, style: Style, border: i32) -> Opening {
    let known = match fixed_size(traits) {
        true => Some(traits.min_size),
        false => Some(traits.size).filter(|(width, height)| *width > 0 && *height > 0),
    };
    let (width, height) = known.map_or(style.float_size, |(width, height)| {
        (width + 2 * border, height + 2 * border)
    });
    Opening::Dialog {
        parent: traits.parent,
        width,
        height,
    }
}

fn fixed_size(traits: &Traits) -> bool {
    let (min_width, min_height) = traits.min_size;
    min_width > 0 && min_height > 0 && traits.min_size == traits.max_size
}

#[cfg(test)]
mod tests {
    use super::{Traits, opening};
    use sparky_tiling::{Opening, Style, WindowId};

    fn janela(app_id: &str) -> Traits {
        Traits {
            app_id: app_id.to_owned(),
            ..Traits::default()
        }
    }

    #[test]
    fn janela_comum_entra_no_mosaico() {
        assert_eq!(opening(&janela("kitty"), Style::SPARKY, 2), Opening::Tiled);
    }

    #[test]
    fn os_aplicativos_de_dialogo_do_sparky_flutuam() {
        assert_eq!(
            opening(&janela("sparky-settings"), Style::SPARKY, 2),
            Opening::Floating(875, 600)
        );
    }

    #[test]
    fn a_janela_de_escolher_arquivos_flutua_como_dialogo() {
        assert_eq!(
            opening(&janela("sparky-file-chooser"), Style::SPARKY, 2),
            Opening::Floating(875, 600)
        );
        assert_eq!(
            opening(&janela("sparky-files"), Style::SPARKY, 2),
            Opening::Tiled
        );
    }

    #[test]
    fn dialogo_abre_sobre_a_janela_mae_no_proprio_tamanho_com_a_borda() {
        let dialogo = Traits {
            dialog: true,
            parent: Some(WindowId(7)),
            size: (580, 250),
            ..janela("code")
        };
        assert_eq!(
            opening(&dialogo, Style::SPARKY, 2),
            Opening::Dialog {
                parent: Some(WindowId(7)),
                width: 584,
                height: 254
            }
        );
    }

    #[test]
    fn dialogo_sem_tamanho_conhecido_usa_o_tamanho_das_flutuantes() {
        let dialogo = Traits {
            dialog: true,
            ..janela("org.gnome.Nautilus")
        };
        assert_eq!(
            opening(&dialogo, Style::SPARKY, 2),
            Opening::Dialog {
                parent: None,
                width: 875,
                height: 600
            }
        );
    }

    #[test]
    fn dialogo_de_tamanho_fixo_usa_o_tamanho_fixo() {
        let dialogo = Traits {
            dialog: true,
            min_size: (400, 300),
            max_size: (400, 300),
            size: (420, 320),
            ..janela("zenity")
        };
        assert_eq!(
            opening(&dialogo, Style::SPARKY, 2),
            Opening::Dialog {
                parent: None,
                width: 404,
                height: 304
            }
        );
    }

    #[test]
    fn tamanho_fixo_flutua_no_proprio_tamanho_com_a_borda() {
        let fixa = Traits {
            min_size: (400, 300),
            max_size: (400, 300),
            ..janela("calculadora")
        };
        assert_eq!(
            opening(&fixa, Style::SPARKY, 2),
            Opening::Floating(404, 304)
        );
    }

    #[test]
    fn so_tamanho_minimo_nao_e_tamanho_fixo() {
        let minima = Traits {
            min_size: (400, 300),
            ..janela("editor")
        };
        assert_eq!(opening(&minima, Style::SPARKY, 2), Opening::Tiled);
    }
}
