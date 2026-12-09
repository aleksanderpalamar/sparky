use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use sparky_icons::third_party_mode::ThirdParty;

use sparky_ui::notice::Notice;

use crate::app::state::Settings;
use crate::app::test_support::{Arquivo, Sparky, painel, salvo, tecla};
use crate::domain::field::Field;
use crate::domain::section::Section;
use crate::domain::system::themes::Theme;
use crate::domain::value::Value;
use crate::ports::Store;
use crate::ports::fake_themes::FakeThemes;

fn painel_com_temas(conteudo: Option<&str>) -> (Settings, Arquivo, Rc<FakeThemes>) {
    let (mut settings, arquivo) = painel(conteudo, Sparky::default());
    let store = Rc::new(FakeThemes::default());
    let theme = Theme::parse("azul", "accent = \"#010203\"").unwrap_or_else(|_| Theme::builtin());
    store.catalog.borrow_mut().themes.push(theme);
    settings.services.themes = Box::new(store.clone());
    settings.reload_system();
    (settings, arquivo, store)
}

#[test]
fn desligar_as_cores_volta_os_icones_originais_antes_de_gravar() {
    let (mut settings, arquivo, store) = painel_com_temas(None);
    settings.set(Field::DockTintedIcons, Value::Flag(false));
    assert_eq!(*store.painted.borrow(), [ThirdParty::Original]);
    assert!(salvo(&arquivo).contains("tinted_icons = false"));
    settings.set(Field::DockTintedIcons, Value::Flag(true));
    assert_eq!(
        *store.painted.borrow(),
        [ThirdParty::Original, ThirdParty::Tinted]
    );
}

#[test]
fn falha_ao_refazer_os_icones_nao_grava_a_escolha() {
    let (mut settings, arquivo, store) = painel_com_temas(None);
    store.failure.set(Some(io::ErrorKind::PermissionDenied));
    settings.set(Field::DockTintedIcons, Value::Flag(false));
    assert!(arquivo.0.borrow().is_none());
    assert!(settings.config.dock.tinted_icons);
    assert!(matches!(settings.notice, Some(Notice::Error(_))));
}

#[test]
fn outros_campos_da_dock_nao_refazem_os_icones() {
    let (mut settings, _, store) = painel_com_temas(None);
    settings.set(Field::DockAutohide, Value::Flag(true));
    assert!(store.painted.borrow().is_empty());
}

#[test]
fn trocar_de_tema_respeita_a_escolha_das_cores() {
    let (mut settings, _, store) = painel_com_temas(Some("[dock]\ntinted_icons = false\n"));
    settings.go(Section::Themes);
    tecla(&mut settings, "l");
    assert_eq!(*store.applied.borrow(), ["azul"]);
    assert_eq!(*store.applied_with.borrow(), [ThirdParty::Original]);
}

struct Travado;

impl Store for Travado {
    fn load(&self) -> io::Result<Option<String>> {
        Ok(None)
    }

    fn save(&self, _: &str) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }

    fn location(&self) -> PathBuf {
        PathBuf::from("/h/.config/sparky/sparky.toml")
    }
}

#[test]
fn falha_ao_gravar_devolve_os_icones_da_escolha_anterior() {
    let (mut settings, _, store) = painel_com_temas(None);
    settings.services.store = Box::new(Travado);
    settings.set(Field::DockTintedIcons, Value::Flag(false));
    assert_eq!(
        *store.painted.borrow(),
        [ThirdParty::Original, ThirdParty::Tinted]
    );
    assert!(settings.config.dock.tinted_icons);
    assert!(matches!(settings.notice, Some(Notice::Error(_))));
}

#[test]
fn configuracao_quebrada_nao_mexe_nos_icones() {
    let (mut settings, _, store) = painel_com_temas(Some("[dock\n"));
    settings.set(Field::DockTintedIcons, Value::Flag(false));
    assert!(store.painted.borrow().is_empty());
    assert!(matches!(settings.notice, Some(Notice::Error(_))));
}
