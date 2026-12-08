use sparky_theme::{Palette, Rgb, TerminalPalette};

use super::paint::{Paint, Role, blend};

fn sparky() -> Paint {
    Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY)
}

#[test]
fn cada_papel_vira_a_cor_do_tema() {
    let paint = sparky();
    assert_eq!(paint.color(Role::Accent), Palette::SPARKY.accent);
    assert_eq!(
        paint.color(Role::Raised),
        Palette::SPARKY.lighter_background
    );
    assert_eq!(paint.color(Role::Red), TerminalPalette::SPARKY.ansi[1]);
    assert_eq!(paint.color(Role::Blue), TerminalPalette::SPARKY.ansi[4]);
}

#[test]
fn o_modelo_recebe_as_cores_no_lugar_dos_papeis() {
    let svg = sparky().fill(r#"<rect fill="@accent@"/><path stroke="@foreground@"/>"#);
    assert_eq!(svg, r##"<rect fill="#e95420"/><path stroke="#f7f7f7"/>"##);
}

#[test]
fn trocar_o_tema_troca_as_cores_do_mesmo_modelo() {
    let tokyo = Paint::new(&Palette::TOKYO_NIGHT, &TerminalPalette::TOKYO_NIGHT);
    assert_eq!(tokyo.fill("@accent@"), "#7aa2f7");
    assert_ne!(tokyo.fill("@accent@"), sparky().fill("@accent@"));
}

#[test]
fn todos_os_papeis_sao_substituidos() {
    let template: String = Role::ALL.iter().map(|role| role.token()).collect();
    assert!(!sparky().fill(&template).contains('@'));
}

#[test]
fn a_tinta_contrasta_com_o_modo_do_tema() {
    let escuro = sparky();
    assert_eq!(escuro.color(Role::Ink), Palette::SPARKY.foreground);
    let claro = Palette {
        mode: sparky_theme::Mode::Light,
        ..Palette::SPARKY
    };
    let claro = Paint::new(&claro, &TerminalPalette::SPARKY);
    assert_eq!(claro.color(Role::Ink), Palette::SPARKY.background);
}

#[test]
fn a_mistura_vai_de_uma_cor_a_outra() {
    let preto = Rgb::new(0, 0, 0);
    let branco = Rgb::new(255, 255, 255);
    assert_eq!(blend(preto, branco, 0.0), preto);
    assert_eq!(blend(preto, branco, 1.0), branco);
    assert_eq!(blend(preto, branco, 0.5), Rgb::new(128, 128, 128));
}

#[test]
fn os_tons_da_pasta_saem_do_destaque_em_direcao_ao_fundo() {
    let paint = sparky();
    let fundo = Palette::SPARKY.background;
    let destaque = Palette::SPARKY.accent;
    assert_eq!(paint.color(Role::AccentBack), blend(destaque, fundo, 0.35));
    assert_eq!(paint.color(Role::AccentMark), blend(destaque, fundo, 0.55));
}

#[test]
fn o_laranja_vem_do_tema_quando_existe() {
    let paint = Paint::from_colors("orange = \"#ff8800\"\nyellow = \"#eeee00\"\n");
    assert_eq!(paint.color(Role::Orange), Rgb::new(0xff, 0x88, 0x00));
}

#[test]
fn sem_laranja_no_tema_usa_o_amarelo() {
    let paint = Paint::from_colors("yellow = \"#eeee00\"\n");
    assert_eq!(paint.color(Role::Orange), Rgb::new(0xee, 0xee, 0x00));
    assert_eq!(
        sparky().color(Role::Orange),
        TerminalPalette::SPARKY.ansi[3]
    );
}

#[test]
fn ler_as_cores_do_arquivo_e_igual_a_montar_pelas_paletas() {
    let cores = "accent = \"#123456\"\nred = \"#aa0000\"\n";
    let lida = Paint::from_colors(cores);
    let montada = Paint::new(
        &Palette::from_colors(cores),
        &TerminalPalette::from_colors(cores),
    );
    assert_eq!(lida.color(Role::Accent), montada.color(Role::Accent));
    assert_eq!(lida.color(Role::Red), montada.color(Role::Red));
}
