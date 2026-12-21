use std::path::Path;

use super::appimage::is_appimage;

#[test]
fn reconhece_appimage_pela_extensao_em_qualquer_caixa() {
    assert!(is_appimage(Path::new("/apps/Creality.AppImage")));
    assert!(is_appimage(Path::new("/apps/tool.appimage")));
}

#[test]
fn outros_arquivos_nao_sao_appimage() {
    assert!(!is_appimage(Path::new("/apps/a.txt")));
    assert!(!is_appimage(Path::new("/apps/AppImage")));
}
