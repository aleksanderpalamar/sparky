use crate::template::fill;

#[test]
fn troca_cada_marcador_pelo_valor() {
    let filled = fill(
        "a {cor} b {cor} {fundo}",
        &[("cor", "#fff"), ("fundo", "#000")],
    );
    assert_eq!(filled, "a #fff b #fff #000");
}

#[test]
fn chaves_do_css_sem_marcador_ficam_como_estao() {
    assert_eq!(
        fill("button { color: {cor}; }", &[("cor", "red")]),
        "button { color: red; }"
    );
}
