use std::path::PathBuf;

use sparky_theme::{Mode, Palette, Rgb, TerminalPalette};

use super::paint::Paint;
use super::third_party::{Format, Original, Source, artwork, target};

fn sparky() -> Paint {
    Paint::new(&Palette::SPARKY, &TerminalPalette::SPARKY)
}

fn original() -> Original {
    Original {
        name: "firefox".to_owned(),
        format: Format::Png,
        bytes: vec![1, 2, 3],
    }
}

#[test]
fn so_os_apps_escolhidos_ganham_icone_recolorido() {
    assert!(target("firefox", "firefox").is_some());
    assert!(target("com.obsproject.Studio", "com.obsproject.Studio").is_some());
    assert!(target("code", "vscode").is_some());
    assert!(target("org.gnome.Calculator", "org.gnome.Calculator").is_none());
    assert!(target("sparky-files", "sparky-files").is_none());
}

#[test]
fn icone_por_nome_e_gravado_com_o_mesmo_nome() {
    let alvo = target("code", "vscode");
    assert_eq!(alvo.as_ref().map(|alvo| alvo.name.as_str()), Some("vscode"));
    assert_eq!(
        alvo.map(|alvo| alvo.source),
        Some(Source::Named("vscode".to_owned()))
    );
}

#[test]
fn icone_por_caminho_e_gravado_com_o_nome_do_app() {
    let alvo = target("jetbrains-webstorm", "/opt/webstorm/bin/webstorm.svg");
    assert_eq!(
        alvo.as_ref().map(|alvo| alvo.name.as_str()),
        Some("jetbrains-webstorm")
    );
    assert_eq!(
        alvo.map(|alvo| alvo.source),
        Some(Source::File(PathBuf::from(
            "/opt/webstorm/bin/webstorm.svg"
        )))
    );
}

#[test]
fn o_formato_vem_da_extensao() {
    assert_eq!(Format::of(&PathBuf::from("/a/b.svg")), Some(Format::Svg));
    assert_eq!(Format::of(&PathBuf::from("/a/b.png")), Some(Format::Png));
    assert_eq!(Format::of(&PathBuf::from("/a/b.xpm")), None);
}

#[test]
fn a_arte_embute_o_original_num_quadro_do_tema() {
    let svg = artwork(&sparky(), &original());
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("data:image/png;base64,AQID"));
    assert!(svg.contains(&format!(
        r#"<rect x="4" y="4" width="56" height="56" fill="{}"/>"#,
        Palette::SPARKY.lighter_background.hex()
    )));
    assert!(svg.contains("feColorMatrix"));
}

#[test]
fn no_tema_escuro_os_tons_vao_do_destaque_ao_texto() {
    let svg = artwork(&sparky(), &original());
    let destaque = Palette::SPARKY.accent;
    let texto = Palette::SPARKY.foreground;
    let esperado = format!(
        r#"<feFuncR type="table" tableValues="{:.3} {:.3}"/>"#,
        f32::from(destaque.red) / 255.0,
        f32::from(texto.red) / 255.0
    );
    assert!(svg.contains(&esperado), "{svg}");
}

#[test]
fn no_tema_claro_sao_tres_tons_do_texto_ao_fundo() {
    let claro = Palette {
        mode: Mode::Light,
        foreground: Rgb::new(0, 0, 0),
        accent: Rgb::new(0, 0, 255),
        background: Rgb::new(255, 255, 255),
        ..Palette::SPARKY
    };
    let svg = artwork(&Paint::new(&claro, &TerminalPalette::SPARKY), &original());
    assert!(
        svg.contains(r#"<feFuncB type="table" tableValues="0.000 1.000 1.000"/>"#),
        "{svg}"
    );
    assert!(
        svg.contains(r#"<feFuncR type="table" tableValues="0.000 0.000 1.000"/>"#),
        "{svg}"
    );
}

#[test]
fn svg_original_e_embutido_como_svg() {
    let svg = artwork(
        &sparky(),
        &Original {
            format: Format::Svg,
            ..original()
        },
    );
    assert!(svg.contains("data:image/svg+xml;base64,"));
}
