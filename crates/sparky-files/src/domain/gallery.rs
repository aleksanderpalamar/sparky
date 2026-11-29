use std::path::Path;

use crate::domain::entry::Kind;
use crate::domain::thumbnail::supported;

pub const PICTURE_SIZE: u32 = 2048;

pub fn neighbor(items: &[(&str, Kind)], current: usize, forward: bool) -> Option<usize> {
    let image = |index: &usize| {
        items
            .get(*index)
            .is_some_and(|(name, kind)| *kind == Kind::File && supported(Path::new(name)))
    };
    match forward {
        true => (current + 1..items.len()).find(image),
        false => (0..current).rev().find(image),
    }
}

#[cfg(test)]
mod tests {
    use super::neighbor;
    use crate::domain::entry::Kind;

    const ITENS: [(&str, Kind); 5] = [
        ("Fotos", Kind::Directory),
        ("a.png", Kind::File),
        ("notas.txt", Kind::File),
        ("b.JPG", Kind::File),
        ("c.webp", Kind::File),
    ];

    #[test]
    fn proxima_e_anterior_pulam_o_que_nao_e_imagem() {
        assert_eq!(neighbor(&ITENS, 1, true), Some(3));
        assert_eq!(neighbor(&ITENS, 3, true), Some(4));
        assert_eq!(neighbor(&ITENS, 3, false), Some(1));
    }

    #[test]
    fn nas_pontas_nao_da_a_volta() {
        assert_eq!(neighbor(&ITENS, 4, true), None);
        assert_eq!(neighbor(&ITENS, 1, false), None);
    }

    #[test]
    fn pasta_com_nome_de_imagem_nao_entra_na_galeria() {
        let itens = [("album.jpg", Kind::Directory), ("a.png", Kind::File)];
        assert_eq!(neighbor(&itens, 1, false), None);
    }
}
