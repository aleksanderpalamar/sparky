use crate::desktop_entry::DesktopEntry;

#[test]
fn le_a_pasta_de_trabalho_e_a_ativacao_por_dbus() {
    let ler = |extra: &str| {
        DesktopEntry::parse(&format!("[Desktop Entry]\nName=App\n{extra}"))
            .map(|entry| (entry.path, entry.dbus_activatable))
    };
    assert_eq!(
        ler("Path=/opt/app\nDBusActivatable=true\n"),
        Some((Some("/opt/app".to_owned()), true))
    );
    assert_eq!(ler("Path=\n"), Some((None, false)));
}
