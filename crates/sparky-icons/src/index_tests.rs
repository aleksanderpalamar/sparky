use super::catalog::Context;
use super::index::index_theme;

#[test]
fn o_tema_se_chama_sparky_e_herda_o_hicolor() {
    let index = index_theme();
    assert!(index.starts_with("[Icon Theme]\nName=Sparky\n"));
    assert!(index.contains("\nInherits=hicolor\n"));
}

#[test]
fn cada_contexto_vira_uma_pasta_escalavel() {
    let index = index_theme();
    for context in Context::ALL {
        let section = format!("[{}]\n", context.folder());
        let start = index
            .find(&section)
            .unwrap_or_else(|| panic!("falta {section}"));
        let body = &index[start..];
        assert!(body.contains("Type=Scalable\n"));
        assert!(body.contains(&format!("Context={}\n", context.name())));
    }
}

#[test]
fn a_lista_de_pastas_cita_todos_os_contextos() {
    let index = index_theme();
    let Some(line) = index.lines().find(|line| line.starts_with("Directories=")) else {
        panic!("sem Directories");
    };
    let folders: Vec<&str> = line["Directories=".len()..].split(',').collect();
    let expected: Vec<&str> = Context::ALL
        .iter()
        .map(|context| context.folder())
        .collect();
    assert_eq!(folders, expected);
}
