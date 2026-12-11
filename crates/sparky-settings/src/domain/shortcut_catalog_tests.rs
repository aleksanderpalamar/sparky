use std::collections::HashSet;

use sparky_config::{Action, Config, binds};
use sparky_tiling::{Direction, Fullscreen};

use super::shortcut_catalog::{Category, Keys, Line, catalog, line_of, lines};

fn compositor() -> Vec<sparky_config::Bind> {
    binds::merged(&Config::default(), "kitty")
}

fn has(keys: &str, action: Action) -> bool {
    compositor()
        .iter()
        .any(|bind| bind.keys == keys && bind.action == action)
}

fn spawns(keys: &str) -> bool {
    compositor()
        .iter()
        .any(|bind| bind.keys == keys && matches!(bind.action, Action::Spawn { .. }))
}

#[test]
fn categorias_seguem_a_ordem_da_lista() {
    let order: Vec<Category> = catalog().iter().fold(Vec::new(), |mut seen, entry| {
        if seen.last() != Some(&entry.category) {
            seen.push(entry.category);
        }
        seen
    });
    assert_eq!(
        order,
        [
            Category::Workspaces,
            Category::Screenshot,
            Category::System,
            Category::Windows
        ]
    );
}

#[test]
fn lista_tem_dezenove_atalhos_sem_repeticao() {
    let entries = catalog();
    let keys: HashSet<&Keys> = entries.iter().map(|entry| &entry.keys).collect();
    assert_eq!(entries.len(), 19);
    assert_eq!(keys.len(), 19);
}

#[test]
fn areas_de_um_a_cinco_existem_no_compositor() {
    for workspace in 1..=5u32 {
        let keys = format!("SUPER + code:{}", workspace + 9);
        assert!(has(&keys, Action::Workspace { workspace }), "{keys}");
        let moved = format!("SUPER + SHIFT + code:{}", workspace + 9);
        assert!(
            has(
                &moved,
                Action::MoveToWorkspace {
                    workspace,
                    follow: true
                }
            ),
            "{moved}"
        );
    }
}

#[test]
fn programas_da_lista_abrem_pelo_compositor() {
    for keys in [
        "SUPER + PRINT",
        "SUPER + RETURN",
        "SUPER + SPACE",
        "SUPER + ESCAPE",
        "SUPER + SHIFT + F",
        "SUPER + ALT + SPACE",
    ] {
        assert!(spawns(keys), "{keys}");
    }
}

#[test]
fn janelas_da_lista_existem_no_compositor() {
    assert!(has("SUPER + Q", Action::CloseWindow));
    assert!(has("SUPER + J", Action::ToggleSplit));
    assert!(has("SUPER + T", Action::ToggleFloating));
    assert!(has(
        "SUPER + F",
        Action::Fullscreen {
            mode: Fullscreen::Monitor
        }
    ));
    assert!(has(
        "SUPER + ALT + F",
        Action::Fullscreen {
            mode: Fullscreen::Maximized
        }
    ));
    for direction in [
        Direction::Left,
        Direction::Right,
        Direction::Up,
        Direction::Down,
    ] {
        assert!(
            compositor()
                .iter()
                .any(|bind| bind.action == Action::Focus { direction })
        );
        assert!(
            compositor()
                .iter()
                .any(|bind| bind.action == Action::Swap { direction })
        );
    }
}

#[test]
fn sparky_files_usa_shift_e_tela_cheia_fica_no_super_f() {
    let entries = catalog();
    let files = entries.iter().find(|entry| entry.label == "shortcut-files");
    let full = entries
        .iter()
        .find(|entry| entry.label == "shortcut-fullscreen");
    assert_eq!(
        files.map(|entry| &entry.keys),
        Some(&Keys::Plain("SUPER + SHIFT + F"))
    );
    assert_eq!(
        full.map(|entry| &entry.keys),
        Some(&Keys::Plain("SUPER + F"))
    );
}

#[test]
fn areas_levam_o_numero_na_descricao() {
    let values: Vec<Option<u32>> = catalog()
        .iter()
        .filter(|entry| entry.category == Category::Workspaces)
        .map(|entry| entry.value)
        .collect();
    assert_eq!(values, [Some(1), Some(2), Some(3), Some(4), Some(5)]);
}

#[test]
fn cada_categoria_abre_com_um_titulo_antes_dos_atalhos() {
    let lines = lines(&catalog());
    assert_eq!(lines.len(), 23);
    assert_eq!(lines[0], Line::Header(Category::Workspaces));
    assert_eq!(lines[1], Line::Entry(0));
    assert_eq!(lines[6], Line::Header(Category::Screenshot));
    assert_eq!(lines[7], Line::Entry(5));
    assert_eq!(lines[22], Line::Entry(18));
}

#[test]
fn foco_no_atalho_aponta_para_a_linha_dele() {
    let lines = lines(&catalog());
    assert_eq!(line_of(&lines, 0), 1);
    assert_eq!(line_of(&lines, 5), 7);
    assert_eq!(line_of(&lines, 18), 22);
    assert_eq!(line_of(&lines, 99), 0);
}
