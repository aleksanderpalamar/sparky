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
    let mut expected: Vec<String> = Context::ALL
        .iter()
        .map(|context| context.folder().to_owned())
        .collect();
    expected.extend(
        super::raster_art::SIZES
            .iter()
            .map(|size| format!("{size}x{size}/apps")),
    );
    assert_eq!(folders, expected);
}

#[test]
fn os_tamanhos_prontos_dos_apps_entram_como_pastas_fixas() {
    let index = index_theme();
    for size in super::raster_art::SIZES {
        let section =
            format!("[{size}x{size}/apps]\nSize={size}\nType=Fixed\nContext=Applications\n");
        assert!(index.contains(&section), "falta {section}");
        assert!(index.contains(&format!("{size}x{size}/apps")));
    }
}
