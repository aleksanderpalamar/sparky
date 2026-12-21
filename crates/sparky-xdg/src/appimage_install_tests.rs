use std::fs;

use crate::appimage_install::integrate;
use crate::origin::Mounted;

fn montado(raiz: &std::path::Path) -> Mounted {
    let mount = raiz.join("mount");
    fs::create_dir_all(&mount).ok();
    fs::write(
        mount.join("tool.desktop"),
        "[Desktop Entry]\nName=Tool\nExec=AppRun %U\nIcon=tool\nType=Application\n",
    )
    .ok();
    fs::write(mount.join("tool.png"), b"\x89PNG\r\n\x1a\nicone").ok();
    Mounted {
        image: raiz.join("Tool-1.0.AppImage"),
        mount: Some(mount),
    }
}

#[test]
fn integra_atalho_e_icone_na_pasta_pessoal() {
    let raiz = tempfile::tempdir().expect("pasta temporária");
    let dados = raiz.path().join("dados");
    let escrito = integrate(&montado(raiz.path()), &dados).ok().flatten();
    let atalho = dados.join("applications/sparky-appimage-tool-1-0.desktop");
    assert_eq!(escrito.as_deref(), Some(atalho.as_path()));
    let texto = fs::read_to_string(&atalho).unwrap_or_default();
    let icone = dados.join("sparky/appimage/tool-1-0.png");
    assert!(texto.contains(&format!("Icon={}", icone.display())));
    assert_eq!(
        fs::read(&icone).ok().as_deref(),
        Some(&b"\x89PNG\r\n\x1a\nicone"[..])
    );
}

#[test]
fn nao_reescreve_quando_ja_esta_integrado() {
    let raiz = tempfile::tempdir().expect("pasta temporária");
    let dados = raiz.path().join("dados");
    let imagem = montado(raiz.path());
    assert!(integrate(&imagem, &dados).ok().flatten().is_some());
    assert_eq!(integrate(&imagem, &dados).ok().flatten(), None);
}

#[test]
fn usa_o_diricon_quando_o_icone_nomeado_nao_existe() {
    let raiz = tempfile::tempdir().expect("pasta temporária");
    let dados = raiz.path().join("dados");
    let imagem = montado(raiz.path());
    let mount = imagem.mount.clone().unwrap_or_default();
    fs::remove_file(mount.join("tool.png")).ok();
    fs::write(mount.join(".DirIcon"), b"<svg/>").ok();
    integrate(&imagem, &dados).ok();
    assert!(dados.join("sparky/appimage/tool-1-0.svg").exists());
}

#[test]
fn sem_montagem_nada_e_escrito() {
    let raiz = tempfile::tempdir().expect("pasta temporária");
    let imagem = Mounted {
        image: raiz.path().join("x.AppImage"),
        mount: None,
    };
    assert_eq!(integrate(&imagem, raiz.path()).ok().flatten(), None);
}

#[test]
fn atualiza_o_atalho_quando_o_appimage_muda_de_pasta() {
    let raiz = tempfile::tempdir().expect("pasta temporária");
    let dados = raiz.path().join("dados");
    let antiga = montado(raiz.path());
    assert!(integrate(&antiga, &dados).ok().flatten().is_some());
    let movida = Mounted {
        image: raiz.path().join("Apps/Tool-1.0.AppImage"),
        mount: antiga.mount.clone(),
    };
    let escrito = integrate(&movida, &dados).ok().flatten();
    let atalho = dados.join("applications/sparky-appimage-tool-1-0.desktop");
    assert_eq!(escrito.as_deref(), Some(atalho.as_path()));
    let texto = fs::read_to_string(&atalho).unwrap_or_default();
    assert!(texto.contains(&format!("TryExec={}", movida.image.display())));
}
