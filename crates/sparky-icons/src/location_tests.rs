use std::path::PathBuf;

use super::location::targets;

#[test]
fn usa_a_pasta_de_dados_do_usuario() {
    let alvos = targets(Some("/dados"), "/home/ana");
    assert_eq!(alvos.theme, PathBuf::from("/dados/icons/Sparky"));
    assert_eq!(alvos.hicolor, PathBuf::from("/dados/icons/hicolor"));
}

#[test]
fn sem_pasta_de_dados_usa_a_padrao_da_home() {
    let esperado = PathBuf::from("/home/ana/.local/share/icons/Sparky");
    assert_eq!(targets(None, "/home/ana").theme, esperado);
    assert_eq!(targets(Some("  "), "/home/ana").theme, esperado);
    assert_eq!(
        targets(None, "/home/ana").hicolor,
        PathBuf::from("/home/ana/.local/share/icons/hicolor")
    );
}
