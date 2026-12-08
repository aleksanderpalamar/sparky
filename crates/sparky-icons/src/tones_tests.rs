use sparky_theme::{Mode, Palette, Rgb, TerminalPalette};

use super::paint::Paint;
use super::tones::{stops, tone};

#[test]
fn no_tema_escuro_a_escala_vai_do_destaque_ao_texto() {
    let paint = Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY);
    assert_eq!(
        stops(&paint),
        vec![Palette::SPARKY.accent, Palette::SPARKY.foreground]
    );
}

#[test]
fn no_tema_claro_a_escala_vai_do_texto_ao_destaque_e_ao_fundo() {
    let claro = Palette {
        mode: Mode::Light,
        ..Palette::SPARKY
    };
    let paint = Paint::new(&claro, &TerminalPalette::SPARKY);
    assert_eq!(
        stops(&paint),
        vec![claro.foreground, claro.accent, claro.background]
    );
}

#[test]
fn preto_e_branco_viram_as_pontas_da_escala() {
    let escala = [Rgb::new(10, 20, 30), Rgb::new(200, 210, 220)];
    assert_eq!(tone(&escala, Rgb::new(0, 0, 0)), escala[0]);
    assert_eq!(tone(&escala, Rgb::new(255, 255, 255)), escala[1]);
}

#[test]
fn o_cinza_medio_fica_no_meio_da_escala() {
    let escala = [
        Rgb::new(0, 0, 0),
        Rgb::new(0, 0, 255),
        Rgb::new(255, 255, 255),
    ];
    assert_eq!(tone(&escala, Rgb::new(128, 128, 128)), Rgb::new(1, 1, 255));
    let duas = [Rgb::new(0, 0, 0), Rgb::new(200, 100, 50)];
    assert_eq!(tone(&duas, Rgb::new(128, 128, 128)), Rgb::new(100, 50, 25));
}

#[test]
fn a_luminancia_pesa_mais_o_verde() {
    let escala = [Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)];
    let verde = tone(&escala, Rgb::new(0, 255, 0));
    let azul = tone(&escala, Rgb::new(0, 0, 255));
    assert!(verde.red > azul.red);
}
