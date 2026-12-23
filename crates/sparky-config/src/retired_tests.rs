use crate::parse;

const ANTIGA: &str = "[general]\n\n[resources]\nenabled = true\nmode = \"adaptive\"\nlearning = false\nnotify = true\nprotected = [\"obs\"]\nobs_guide = false\n";

#[test]
fn configuracao_com_a_secao_antiga_de_recursos_continua_abrindo() {
    assert!(parse(ANTIGA).is_ok());
}

#[test]
fn a_secao_antiga_de_recursos_nao_e_mais_gravada() {
    let config = parse(ANTIGA).unwrap_or_default();
    let texto = toml::to_string(&config).unwrap_or_default();
    assert!(!texto.contains("resources"));
}
