use std::fs;

use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::clip::Pasted;
use crate::domain::clip_content::{Content, ContentKind};
use crate::domain::context::{Action, Target};

fn colar(cena: &mut Cena) {
    cena.mandar(Message::Key(Key::Character("v".into()), Modifiers::CTRL));
}

fn conteudo(kind: ContentKind, extension: &'static str, bytes: &[u8]) -> Pasted {
    Pasted::Content(Content {
        kind,
        extension,
        bytes: bytes.to_vec(),
    })
}

#[test]
fn colar_imagem_de_fora_cria_o_arquivo_e_seleciona() {
    let mut cena = Cena::nova();
    *cena.area.leitura.borrow_mut() = conteudo(ContentKind::Image, "png", b"\x89PNG");
    colar(&mut cena);
    let criado = cena.work().join("Imagem colada.png");
    assert_eq!(fs::read(&criado).unwrap_or_default(), b"\x89PNG");
    assert_eq!(cena.selecionado().as_deref(), Some("Imagem colada.png"));
    colar(&mut cena);
    assert!(cena.work().join("Imagem colada (cópia).png").exists());
    assert_eq!(fs::read(&criado).unwrap_or_default(), b"\x89PNG");
}

#[test]
fn colar_texto_e_video_usa_a_extensao_do_tipo() {
    let mut cena = Cena::nova();
    *cena.area.leitura.borrow_mut() = conteudo(ContentKind::Text, "txt", "olá\nmundo".as_bytes());
    colar(&mut cena);
    let texto = fs::read_to_string(cena.work().join("Texto colado.txt"));
    assert_eq!(texto.ok().as_deref(), Some("olá\nmundo"));
    *cena.area.leitura.borrow_mut() = conteudo(ContentKind::Video, "mp4", b"ftyp");
    colar(&mut cena);
    assert!(cena.work().join("Vídeo colado.mp4").exists());
}

#[test]
fn ctrl_z_apaga_o_arquivo_colado() {
    let mut cena = Cena::nova();
    *cena.area.leitura.borrow_mut() = conteudo(ContentKind::Text, "txt", b"x");
    colar(&mut cena);
    cena.concluir(Message::Key(Key::Character("z".into()), Modifiers::CTRL));
    assert!(!cena.work().join("Texto colado.txt").exists());
}

#[test]
fn ctrl_shift_c_copia_os_caminhos_como_texto() {
    let mut cena = Cena::nova();
    assert!(fs::write(cena.work().join("nome com espaço.txt"), "x").is_ok());
    cena.files.refresh();
    for nome in ["a.txt", "nome com espaço.txt"] {
        cena.files.listing.select_name(nome);
        cena.files.listing.toggle_mark();
    }
    cena.mandar(Message::Key(
        Key::Character("C".into()),
        Modifiers::CTRL | Modifiers::SHIFT,
    ));
    let esperado = format!(
        "{}\n{}",
        cena.work().join("a.txt").display(),
        cena.work().join("nome com espaço.txt").display()
    );
    assert_eq!(cena.area.textos.borrow().clone(), [esperado]);
    assert!(cena.area.ofertas.borrow().is_empty());
}

#[test]
fn menu_da_area_vazia_copia_o_caminho_da_pasta() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    assert!(
        cena.files
            .menu_rows(Target::Background)
            .iter()
            .any(|row| row.offers(Action::CopyPath))
    );
    cena.mandar(Message::ContextBackground);
    cena.mandar(Message::ContextAction(Action::CopyPath));
    assert_eq!(
        cena.area.textos.borrow().clone(),
        [cena.work().display().to_string()]
    );
}
