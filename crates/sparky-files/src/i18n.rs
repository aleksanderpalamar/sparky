use std::sync::OnceLock;

use fluent_bundle::FluentArgs;
use sparky_i18n::Catalog;

const PORTUGUESE: &str = include_str!("../../../data/i18n/pt-BR/files.ftl");
const ENGLISH: &str = include_str!("../../../data/i18n/en/files.ftl");
static CATALOG: OnceLock<Result<Catalog, String>> = OnceLock::new();

#[cfg(test)]
fn load_catalog() -> Result<Catalog, String> {
    Catalog::new(&sparky_i18n::Locale::parse("pt-BR"), PORTUGUESE, ENGLISH)
}

#[cfg(not(test))]
fn load_catalog() -> Result<Catalog, String> {
    Catalog::for_domain("files", PORTUGUESE, ENGLISH)
}

pub fn text(key: &str) -> String {
    message(key, None)
}

pub fn message(key: &str, args: Option<&FluentArgs<'_>>) -> String {
    CATALOG
        .get_or_init(load_catalog)
        .as_ref()
        .ok()
        .and_then(|catalog| catalog.message(key, args))
        .unwrap_or_else(|| key.to_owned())
}

pub fn counted(key: &str, count: usize) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count);
    message(key, Some(&args))
}

pub fn with(key: &str, name: &str, value: String) -> String {
    let mut args = FluentArgs::new();
    args.set(name, value);
    message(key, Some(&args))
}

#[cfg(test)]
mod tests {
    use sparky_i18n::{Catalog, Locale};

    use super::{ENGLISH, PORTUGUESE};

    #[test]
    fn traduz_menu_de_contexto() {
        let english = Catalog::new(&Locale::parse("en-US"), PORTUGUESE, ENGLISH).unwrap();
        assert_eq!(english.text("menu-open").as_deref(), Some("Open"));
        assert_eq!(
            english.text("menu-restore-all").as_deref(),
            Some("Restore all")
        );
    }

    #[test]
    fn data_e_hora_seguem_o_idioma_e_sempre_24h() {
        let mut args = fluent_bundle::FluentArgs::new();
        for (key, value) in [
            ("day", "28"),
            ("month", "11"),
            ("year", "2026"),
            ("hour", "14"),
            ("minute", "05"),
        ] {
            args.set(key, value);
        }
        let english = Catalog::new(&Locale::parse("en-US"), PORTUGUESE, ENGLISH).unwrap();
        let portugues = Catalog::new(&Locale::parse("pt-BR"), PORTUGUESE, ENGLISH).unwrap();
        assert_eq!(
            english.message("date-time", Some(&args)).as_deref(),
            Some("11/28/2026 14:05")
        );
        assert_eq!(
            portugues.message("date-time", Some(&args)).as_deref(),
            Some("28/11/2026 14:05")
        );
    }
}
