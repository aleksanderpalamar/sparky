use std::path::Path;

use crate::domain::thumbnail::supported;

pub const PICTURE_SIZE: u32 = 2048;

pub fn neighbor(names: &[&str], current: usize, forward: bool) -> Option<usize> {
    let image = |index: &usize| {
        names
            .get(*index)
            .is_some_and(|name| supported(Path::new(name)))
    };
    match forward {
        true => (current + 1..names.len()).find(image),
        false => (0..current).rev().find(image),
    }
}

#[cfg(test)]
mod tests {
    use super::neighbor;

    const NOMES: [&str; 5] = ["Fotos", "a.png", "notas.txt", "b.JPG", "c.webp"];

    #[test]
    fn proxima_e_anterior_pulam_o_que_nao_e_imagem() {
        assert_eq!(neighbor(&NOMES, 1, true), Some(3));
        assert_eq!(neighbor(&NOMES, 3, true), Some(4));
        assert_eq!(neighbor(&NOMES, 3, false), Some(1));
    }

    #[test]
    fn nas_pontas_nao_da_a_volta() {
        assert_eq!(neighbor(&NOMES, 4, true), None);
        assert_eq!(neighbor(&NOMES, 1, false), None);
    }
}
