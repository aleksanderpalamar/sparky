use std::path::PathBuf;

use super::location::target;

#[test]
fn usa_a_pasta_de_dados_do_usuario() {
    assert_eq!(
        target(Some("/dados"), "/home/ana"),
        PathBuf::from("/dados/icons/Sparky")
    );
}

#[test]
fn sem_pasta_de_dados_usa_a_padrao_da_home() {
    assert_eq!(
        target(None, "/home/ana"),
        PathBuf::from("/home/ana/.local/share/icons/Sparky")
    );
    assert_eq!(
        target(Some("  "), "/home/ana"),
        PathBuf::from("/home/ana/.local/share/icons/Sparky")
    );
}
