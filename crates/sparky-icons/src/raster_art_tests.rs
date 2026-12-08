use image::{ImageFormat, Rgba, RgbaImage};
use sparky_theme::Rgb;

use super::raster_art::{SIZES, tiles};

const QUADRO: Rgb = Rgb::new(40, 40, 40);
const ESCALA: [Rgb; 2] = [Rgb::new(200, 0, 0), Rgb::new(0, 0, 200)];

fn png(imagem: &RgbaImage) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    assert!(imagem.write_to(&mut bytes, ImageFormat::Png).is_ok());
    bytes.into_inner()
}

fn ler(bytes: &[u8]) -> RgbaImage {
    match image::load_from_memory(bytes) {
        Ok(imagem) => imagem.to_rgba8(),
        Err(erro) => panic!("png invalido: {erro}"),
    }
}

#[test]
fn gera_um_png_por_tamanho() {
    let original = RgbaImage::from_pixel(256, 256, Rgba([255, 255, 255, 255]));
    let Some(gerados) = tiles(&png(&original), QUADRO, &ESCALA) else {
        panic!("sem tiles");
    };
    let tamanhos: Vec<u32> = gerados.iter().map(|(tamanho, _)| *tamanho).collect();
    assert_eq!(tamanhos, SIZES.to_vec());
    for (tamanho, bytes) in &gerados {
        assert_eq!(ler(bytes).dimensions(), (*tamanho, *tamanho));
    }
}

#[test]
fn o_quadro_tem_cantos_retos_e_o_logo_fica_recolorido_no_centro() {
    let original = RgbaImage::from_pixel(256, 256, Rgba([255, 255, 255, 255]));
    let Some(gerados) = tiles(&png(&original), QUADRO, &ESCALA) else {
        panic!("sem tiles");
    };
    let Some((_, bytes)) = gerados.iter().find(|(tamanho, _)| *tamanho == 64) else {
        panic!("sem 64");
    };
    let imagem = ler(bytes);
    assert_eq!(imagem.get_pixel(0, 0)[3], 0);
    assert_eq!(*imagem.get_pixel(4, 4), Rgba([40, 40, 40, 255]));
    assert_eq!(*imagem.get_pixel(59, 59), Rgba([40, 40, 40, 255]));
    assert_eq!(*imagem.get_pixel(32, 32), Rgba([0, 0, 200, 255]));
}

#[test]
fn a_transparencia_do_original_mostra_o_quadro() {
    let original = RgbaImage::from_pixel(256, 256, Rgba([0, 0, 0, 0]));
    let Some(gerados) = tiles(&png(&original), QUADRO, &ESCALA) else {
        panic!("sem tiles");
    };
    let Some((_, bytes)) = gerados.iter().find(|(tamanho, _)| *tamanho == 64) else {
        panic!("sem 64");
    };
    assert_eq!(*ler(bytes).get_pixel(32, 32), Rgba([40, 40, 40, 255]));
}

#[test]
fn arquivo_que_nao_e_imagem_nao_gera_nada() {
    assert!(tiles(b"nada", QUADRO, &ESCALA).is_none());
}
