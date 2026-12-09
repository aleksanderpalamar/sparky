pub trait InitialState {
    fn fullscreen(&self, window: u32) -> bool;
}

pub fn opens_fullscreen(states: &[u32], fullscreen: u32) -> bool {
    states.contains(&fullscreen)
}

#[cfg(test)]
mod tests {
    use super::opens_fullscreen;

    const FULLSCREEN: u32 = 0x1f4;
    const ABOVE: u32 = 0x1f9;

    #[test]
    fn janela_que_pede_tela_cheia_antes_de_aparecer_abre_em_tela_cheia() {
        assert!(opens_fullscreen(&[ABOVE, FULLSCREEN], FULLSCREEN));
    }

    #[test]
    fn janela_sem_o_pedido_abre_como_sempre() {
        assert!(!opens_fullscreen(&[ABOVE], FULLSCREEN));
        assert!(!opens_fullscreen(&[], FULLSCREEN));
    }
}
