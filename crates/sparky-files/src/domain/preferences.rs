use crate::domain::grid::ViewMode;
use crate::domain::order::Folders;
use crate::domain::typing::Typing;
use crate::domain::zoom::Zooms;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Click {
    #[default]
    Double,
    Single,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Recents {
    #[default]
    Shown,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Folders(Folders),
    Click(Click),
    Recents(Recents),
    Zoom(ViewMode, u16),
    Typing(Typing),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preference {
    FoldersFirst,
    SingleClick,
    ShowRecents,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Preferences {
    pub folders: Folders,
    pub click: Click,
    pub zooms: Zooms,
    pub typing: Typing,
    pub recents: Recents,
}

impl Preferences {
    pub fn is_on(self, preference: Preference) -> bool {
        match preference {
            Preference::FoldersFirst => self.folders == Folders::First,
            Preference::SingleClick => self.click == Click::Single,
            Preference::ShowRecents => self.recents == Recents::Shown,
        }
    }

    pub fn toggled(self, preference: Preference) -> Self {
        match preference {
            Preference::FoldersFirst => Self {
                folders: match self.folders {
                    Folders::First => Folders::Mixed,
                    Folders::Mixed => Folders::First,
                },
                ..self
            },
            Preference::SingleClick => Self {
                click: match self.click {
                    Click::Double => Click::Single,
                    Click::Single => Click::Double,
                },
                ..self
            },
            Preference::ShowRecents => Self {
                recents: match self.recents {
                    Recents::Shown => Recents::Hidden,
                    Recents::Hidden => Recents::Shown,
                },
                ..self
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Preference, Preferences};

    #[test]
    fn padrao_tem_pastas_primeiro_e_clique_duplo() {
        let padrao = Preferences::default();
        assert!(padrao.is_on(Preference::FoldersFirst));
        assert!(!padrao.is_on(Preference::SingleClick));
    }

    #[test]
    fn alternar_muda_so_a_opcao_escolhida_e_volta() {
        let padrao = Preferences::default();
        let um_clique = padrao.toggled(Preference::SingleClick);
        assert!(um_clique.is_on(Preference::SingleClick));
        assert!(um_clique.is_on(Preference::FoldersFirst));
        assert_eq!(um_clique.toggled(Preference::SingleClick), padrao);
    }
}
