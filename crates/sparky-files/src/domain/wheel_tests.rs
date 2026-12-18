use super::wheel::Carry;

#[test]
fn giro_inteiro_rola_na_hora() {
    let mut sobra = Carry::default();
    assert_eq!(sobra.take(3.0), 3);
    assert_eq!(sobra.take(-3.0), -3);
}

#[test]
fn movimentos_pequenos_se_somam_ate_virar_linha() {
    let mut sobra = Carry::default();
    let linhas: isize = (0..12).map(|_| sobra.take(0.25)).sum();
    assert_eq!(linhas, 3);
}

#[test]
fn trocar_de_direcao_descarta_a_sobra_da_direcao_anterior() {
    let mut sobra = Carry::default();
    assert_eq!(sobra.take(0.75), 0);
    assert_eq!(sobra.take(-0.5), 0);
    assert_eq!(sobra.take(-0.5), -1);
}
