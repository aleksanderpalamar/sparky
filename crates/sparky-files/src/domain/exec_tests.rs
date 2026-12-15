use std::ffi::OsString;
use std::path::Path;

use super::exec::arguments;

const ARQUIVO: &str = "/tmp/Peças 1/placa mãe.stl";
const URI: &str = "file:///tmp/Pe%C3%A7as%201/placa%20m%C3%A3e.stl";

fn montar(exec: &str) -> Option<Vec<OsString>> {
    arguments(exec, Path::new(ARQUIVO), URI)
}

fn textos(lista: &[&str]) -> Option<Vec<OsString>> {
    Some(lista.iter().map(OsString::from).collect())
}

#[test]
fn o_caminho_com_espacos_entra_como_um_argumento_so() {
    assert_eq!(
        montar("FreeCAD - --single-instance %F"),
        textos(&["FreeCAD", "-", "--single-instance", ARQUIVO])
    );
    assert_eq!(montar("vim %f"), textos(&["vim", ARQUIVO]));
}

#[test]
fn app_que_pede_endereco_recebe_a_uri() {
    assert_eq!(montar("firefox %u"), textos(&["firefox", URI]));
    assert_eq!(
        montar("vlc --started %U"),
        textos(&["vlc", "--started", URI])
    );
}

#[test]
fn sem_lugar_marcado_o_arquivo_vai_no_fim() {
    assert_eq!(
        montar("visor --novo"),
        textos(&["visor", "--novo", ARQUIVO])
    );
}

#[test]
fn aspas_e_porcento_seguem_a_especificacao() {
    assert_eq!(
        montar(r#""/opt/Meu App/app" --zoom=50%% %i --arquivo=%f"#),
        textos(&[
            "/opt/Meu App/app",
            "--zoom=50%",
            &format!("--arquivo={ARQUIVO}")
        ])
    );
    assert_eq!(
        montar(r#"sh -c "\\$SHELL -i" %f"#),
        textos(&["sh", "-c", "$SHELL -i", ARQUIVO])
    );
}

#[test]
fn comando_vazio_ou_com_aspas_abertas_e_recusado() {
    assert_eq!(montar("  "), None);
    assert_eq!(montar(r#""app %f"#), None);
}
