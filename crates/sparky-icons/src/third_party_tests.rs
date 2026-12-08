use std::path::PathBuf;

use sparky_theme::{Palette, TerminalPalette};

use super::paint::Paint;
use super::third_party::{Art, Format, Original, Source, artwork, target};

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
fn svg_original_vira_vetor_recolorido_dentro_do_quadro() {
    let Some(Art::Vector(svg)) = artwork(
        &sparky(),
        &Original {
            format: Format::Svg,
            bytes: br##"<svg><path fill="#000000"/></svg>"##.to_vec(),
            ..original()
        },
    ) else {
        panic!("esperava vetor");
    };
    let tile = Palette::SPARKY.lighter_background.hex();
    assert!(svg.contains(&format!(
        r#"<rect x="4" y="4" width="56" height="56" fill="{tile}"/>"#
    )));
    assert!(!svg.contains("filter"));
    let recolorido = format!(
        r#"<svg><path fill="{}"/></svg>"#,
        Palette::SPARKY.accent.hex()
    );
    let embutido = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, recolorido);
    assert!(svg.contains(&format!("data:image/svg+xml;base64,{embutido}")));
}

#[test]
fn png_original_vira_os_tamanhos_prontos() {
    let imagem = image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 255]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    assert!(imagem.write_to(&mut bytes, image::ImageFormat::Png).is_ok());
    let arte = artwork(
        &sparky(),
        &Original {
            bytes: bytes.into_inner(),
            ..original()
        },
    );
    assert!(matches!(arte, Some(Art::Raster(tamanhos)) if tamanhos.len() == 6));
}

#[test]
fn original_ilegivel_nao_gera_arte() {
    assert!(artwork(&sparky(), &original()).is_none());
    let svg_quebrado = Original {
        format: Format::Svg,
        bytes: vec![0xff, 0xfe],
        ..original()
    };
    assert!(artwork(&sparky(), &svg_quebrado).is_none());
}
