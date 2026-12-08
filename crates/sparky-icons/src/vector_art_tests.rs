use sparky_theme::Rgb;

use super::vector_art::recolor;

const ESCALA: [Rgb; 2] = [Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)];

#[test]
fn troca_cores_em_hexadecimal_longo_e_curto() {
    let svg = recolor(r##"<path fill="#ffffff" stroke="#000"/>"##, &ESCALA);
    assert_eq!(svg, r##"<path fill="#ffffff" stroke="#000000"/>"##);
}

#[test]
fn troca_cores_dentro_de_estilos_e_gradientes() {
    let escala = [Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)];
    let svg = recolor(
        r##"<style>.a{fill:#FFF}</style><stop style="stop-color:#000000"/><stop stop-color="rgb(255, 255, 255)"/>"##,
        &escala,
    );
    assert_eq!(
        svg,
        r##"<style>.a{fill:#0000ff}</style><stop style="stop-color:#ff0000"/><stop stop-color="#0000ff"/>"##
    );
}

#[test]
fn troca_branco_e_preto_por_nome() {
    let escala = [Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)];
    let svg = recolor(r#"<rect fill="white"/><rect style="fill:black"/>"#, &escala);
    assert_eq!(
        svg,
        r##"<rect fill="#0000ff"/><rect style="fill:#ff0000"/>"##
    );
}

#[test]
fn nao_mexe_em_referencias_nem_em_ids() {
    let original = r##"<use href="#abc123"/><path fill="url(#def456)"/><g id="a"/>"##;
    assert_eq!(recolor(original, &ESCALA), original);
}

#[test]
fn nao_confunde_palavras_que_contem_nomes_de_cor() {
    let original = r#"<g class="whitespace blackboard"/>"#;
    assert_eq!(recolor(original, &ESCALA), original);
}
