use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::load::ConfigError;

pub const FILES: &str = "files";
pub const FILE_CHOOSER: &str = "file_chooser";
const FILE: &str = "files.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FilesConfig {
    pub files: FileManager,
    pub file_chooser: FileManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FileManager {
    pub folders_first: bool,
    pub single_click: bool,
    pub zoom_grid: u16,
    pub zoom_list: u16,
}

impl Default for FileManager {
    fn default() -> Self {
        Self {
            folders_first: true,
            single_click: false,
            zoom_grid: 100,
            zoom_list: 100,
        }
    }
}

pub fn parse_files(contents: &str) -> Result<FilesConfig, ConfigError> {
    toml::from_str(contents).map_err(|error| ConfigError::Invalid(error.message().to_owned()))
}

pub fn files_path(config_home: Option<&str>, home: &str) -> PathBuf {
    crate::load::path(config_home, home).with_file_name(FILE)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::{FileManager, files_path, parse_files};

    #[test]
    fn por_padrao_pastas_vem_primeiro_com_clique_duplo_e_zoom_100() {
        let Ok(config) = parse_files("") else {
            panic!("arquivo vazio deveria ser aceito");
        };
        assert_eq!(config.files, FileManager::default());
        assert_eq!(config.file_chooser, FileManager::default());
        assert!(config.files.folders_first);
        assert!(!config.files.single_click);
    }

    #[test]
    fn gerenciador_e_seletor_tem_secoes_separadas() {
        let texto = "[files]\nsingle_click = true\nzoom_grid = 150\n\n[file_chooser]\nfolders_first = false\n";
        let Ok(config) = parse_files(texto) else {
            panic!("as secoes de arquivos deveriam ser aceitas");
        };
        assert!(config.files.single_click);
        assert_eq!(config.files.zoom_grid, 150);
        assert!(config.files.folders_first);
        assert!(!config.file_chooser.folders_first);
        assert!(!config.file_chooser.single_click);
    }

    #[test]
    fn chave_desconhecida_e_recusada() {
        assert!(parse_files("[files]\nzoom = 2\n").is_err());
    }

    #[test]
    fn o_arquivo_fica_ao_lado_do_config_do_sparky_e_nao_e_o_mesmo() {
        assert_eq!(
            files_path(None, "/home/ana"),
            PathBuf::from("/home/ana/.config/sparky/files.toml")
        );
        assert_ne!(
            files_path(None, "/home/ana"),
            crate::load::path(None, "/home/ana")
        );
    }
}
