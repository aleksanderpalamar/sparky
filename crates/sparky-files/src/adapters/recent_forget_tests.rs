use std::fs;

use super::recent_forget::{Forget, forget};
use super::sidebar_recent::read_recent;
use crate::domain::sidebar_location::SidebarTarget;

fn uri(path: &std::path::Path) -> String {
    gio::prelude::FileExt::uri(&gio::File::for_path(path)).to_string()
}

fn cenario() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    let a = dir.path().join("a.txt");
    let b = dir.path().join("b c.txt");
    assert!(fs::write(&a, "a").is_ok() && fs::write(&b, "b").is_ok());
    let xbel = format!(
        "<?xml version=\"1.0\"?>\n<xbel version=\"1.0\">\n<bookmark href=\"{}\" visited=\"2026-01-01T00:00:00Z\"><info><metadata/></info></bookmark>\n<bookmark href=\"{}\" visited=\"2026-02-01T00:00:00Z\"/>\n</xbel>\n",
        uri(&a),
        uri(&b)
    );
    assert!(fs::write(dir.path().join("recently-used.xbel"), xbel).is_ok());
    (dir, a, b)
}

#[test]
fn remover_um_recente_tira_so_ele_e_preserva_o_arquivo() {
    let (dir, a, b) = cenario();
    assert_eq!(
        forget(dir.path(), Forget::These(std::slice::from_ref(&a))),
        Ok(())
    );
    let alvos: Vec<_> = read_recent(dir.path())
        .unwrap_or_default()
        .into_iter()
        .map(|item| item.target)
        .collect();
    assert_eq!(alvos, [SidebarTarget::Local(b)]);
    assert_eq!(fs::read_to_string(&a).ok().as_deref(), Some("a"));
}

#[test]
fn limpar_tira_todos_e_mantem_o_xbel_valido() {
    let (dir, a, b) = cenario();
    assert_eq!(forget(dir.path(), Forget::All), Ok(()));
    assert_eq!(read_recent(dir.path()).map(|items| items.len()), Ok(0));
    assert!(a.exists() && b.exists());
    let texto = fs::read_to_string(dir.path().join("recently-used.xbel")).unwrap_or_default();
    assert!(texto.contains("<xbel"));
}

#[test]
fn sem_arquivo_de_recentes_nao_falha() {
    let Ok(dir) = tempfile::tempdir() else {
        panic!("sem pasta temporaria")
    };
    assert_eq!(forget(dir.path(), Forget::All), Ok(()));
}

#[test]
fn reescrever_o_historico_mantem_as_permissoes_do_arquivo() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, a, _) = cenario();
    let historico = dir.path().join("recently-used.xbel");
    for modo in [0o600, 0o640] {
        assert!(fs::set_permissions(&historico, fs::Permissions::from_mode(modo)).is_ok());
        assert_eq!(
            forget(dir.path(), Forget::These(std::slice::from_ref(&a))),
            Ok(())
        );
        let atual = fs::metadata(&historico).map(|dados| dados.permissions().mode() & 0o777);
        assert_eq!(atual.ok(), Some(modo));
    }
}
