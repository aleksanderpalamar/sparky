use super::data_dirs::with_flatpak;

const HOME: &str = "/home/eu/.local/share";

#[test]
fn sem_as_pastas_do_flatpak_elas_entram_na_frente() {
    assert_eq!(
        with_flatpak(Some("/usr/local/share:/usr/share"), HOME),
        "/home/eu/.local/share/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/local/share:/usr/share"
    );
}

#[test]
fn com_as_pastas_ja_presentes_nada_se_repete() {
    let atual =
        "/home/eu/.local/share/flatpak/exports/share/:/var/lib/flatpak/exports/share:/usr/share";
    assert_eq!(with_flatpak(Some(atual), HOME), atual);
}

#[test]
fn sem_variavel_usa_o_padrao_do_sistema() {
    assert_eq!(
        with_flatpak(None, HOME),
        "/home/eu/.local/share/flatpak/exports/share:/var/lib/flatpak/exports/share:/usr/local/share:/usr/share"
    );
    assert_eq!(with_flatpak(Some(""), HOME), with_flatpak(None, HOME));
}
