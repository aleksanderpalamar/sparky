use super::bounce::{Bounce, LIMIT, PERIOD};

#[test]
fn comeca_no_chao_e_sobe_ate_o_topo_no_meio_do_pulo() {
    let bounce = Bounce::new();
    assert_eq!(bounce.lift(0.0), Some(0.0));
    let top = bounce.lift(PERIOD / 2.0).unwrap_or_default();
    assert!((top - 1.0).abs() < 1e-4, "{top}");
}

#[test]
fn volta_ao_chao_ao_fim_de_cada_pulo() {
    let bounce = Bounce::new();
    let ground = bounce.lift(PERIOD).unwrap_or(1.0);
    assert!(ground.abs() < 1e-4, "{ground}");
    let again = bounce.lift(PERIOD * 1.5).unwrap_or_default();
    assert!((again - 1.0).abs() < 1e-4);
}

#[test]
fn desiste_depois_do_limite() {
    let bounce = Bounce::new();
    assert!(bounce.lift(LIMIT - 0.01).is_some());
    assert_eq!(bounce.lift(LIMIT), None);
}

#[test]
fn janela_aberta_termina_o_pulo_atual_antes_de_parar() {
    let mut bounce = Bounce::new();
    bounce.land(PERIOD * 2.3);
    assert!(bounce.lift(PERIOD * 2.9).is_some());
    assert_eq!(bounce.lift(PERIOD * 3.0), None);
}

#[test]
fn janela_aberta_logo_no_clique_ainda_da_um_pulo() {
    let mut bounce = Bounce::new();
    bounce.land(0.0);
    assert!(bounce.lift(PERIOD / 2.0).is_some());
    assert_eq!(bounce.lift(PERIOD), None);
}

#[test]
fn pousar_nunca_estende_o_limite() {
    let mut bounce = Bounce::new();
    bounce.land(LIMIT + 5.0);
    assert_eq!(bounce.lift(LIMIT), None);
}
