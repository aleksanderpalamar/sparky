use std::time::Duration;

pub const PREFIX_TIMEOUT: Duration = Duration::from_millis(1000);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Typing {
    #[default]
    Shortcuts,
    Search,
    Path,
    Prefix,
}

pub fn prefix_match(names: &[&str], cursor: Option<usize>, prefix: &str) -> Option<usize> {
    let wanted = prefix.to_lowercase();
    if names.is_empty() || wanted.is_empty() {
        return None;
    }
    let start = match (cursor, wanted.chars().count()) {
        (None, _) => 0,
        (Some(cursor), 1) => cursor + 1,
        (Some(cursor), _) => cursor,
    };
    (0..names.len())
        .map(|offset| (start + offset) % names.len())
        .find(|index| {
            names
                .get(*index)
                .is_some_and(|name| name.to_lowercase().starts_with(&wanted))
        })
}

#[cfg(test)]
mod tests {
    use super::prefix_match;

    const NOMES: [&str; 5] = ["Fotos", "a.txt", "abc", "Apps", "b.txt"];

    #[test]
    fn uma_letra_vai_para_o_proximo_item_com_ela_e_da_a_volta() {
        assert_eq!(prefix_match(&NOMES, Some(0), "a"), Some(1));
        assert_eq!(prefix_match(&NOMES, Some(1), "a"), Some(2));
        assert_eq!(prefix_match(&NOMES, Some(3), "A"), Some(1));
    }

    #[test]
    fn mais_letras_ficam_no_item_atual_enquanto_ele_combina() {
        assert_eq!(prefix_match(&NOMES, Some(2), "ab"), Some(2));
        assert_eq!(prefix_match(&NOMES, Some(1), "ap"), Some(3));
    }

    #[test]
    fn sem_combinacao_nao_seleciona() {
        assert_eq!(prefix_match(&NOMES, Some(0), "z"), None);
        assert_eq!(prefix_match(&[], Some(0), "a"), None);
    }

    #[test]
    fn sem_selecao_a_busca_comeca_do_primeiro_item() {
        assert_eq!(prefix_match(&NOMES, None, "f"), Some(0));
        assert_eq!(prefix_match(&NOMES, None, "a"), Some(1));
    }
}
