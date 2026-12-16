use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::icon::{Symbol, handle};
use super::nav::symbol;
use crate::domain::section::Section;

fn sources(folder: &Path) -> Vec<PathBuf> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .flat_map(|path| match path.is_dir() {
            true => sources(&path),
            false => vec![path],
        })
        .collect()
}

fn private_use(code: u32) -> bool {
    matches!(code, 0xe000..=0xf8ff | 0xf0000..=0x10ffff)
}

fn escaped(text: &str) -> bool {
    text.split("\\u{")
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .filter_map(|code| u32::from_str_radix(code, 16).ok())
        .any(private_use)
}

#[test]
fn nenhum_icone_depende_de_uma_fonte_instalada() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = sources(&root);
    assert!(!files.is_empty());
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        let glyph = text.chars().any(|letter| private_use(letter as u32));
        assert!(!glyph && !escaped(&text), "{}", path.display());
    }
}

#[test]
fn todo_simbolo_esta_embutido_no_programa() {
    for symbol in Symbol::ALL {
        assert!(handle(symbol).is_some(), "{symbol:?}");
    }
}

#[test]
fn cada_secao_tem_o_proprio_simbolo() {
    let symbols: BTreeSet<&str> = Section::ALL
        .iter()
        .map(|section| symbol(*section).name())
        .collect();
    assert_eq!(symbols.len(), Section::ALL.len());
}
