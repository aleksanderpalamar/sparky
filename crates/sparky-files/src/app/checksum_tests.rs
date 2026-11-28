use std::fs;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::properties::Checksum;

const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

fn propriedades(cena: &mut Cena, nome: &str) {
    cena.files.listing.select_name(nome);
    cena.mandar(Message::Key(Key::Named(Named::Enter), Modifiers::ALT));
}

fn soma(cena: &Cena) -> Option<Checksum> {
    cena.files
        .details
        .as_ref()
        .map(|details| details.checksum.clone())
}

fn cena() -> Cena {
    let cena = Cena::nova();
    assert!(fs::write(cena.work().join("a.txt"), "abc").is_ok());
    cena
}

#[test]
fn o_checksum_so_e_calculado_quando_pedido() {
    let mut cena = cena();
    propriedades(&mut cena, "a.txt");
    assert_eq!(soma(&cena), Some(Checksum::Available));
    cena.concluir(Message::CalculateChecksum);
    assert_eq!(soma(&cena), Some(Checksum::Done(ABC.to_owned())));
}

#[test]
fn pasta_nao_oferece_checksum() {
    let mut cena = cena();
    propriedades(&mut cena, "Fotos");
    assert_eq!(soma(&cena), Some(Checksum::None));
    cena.mandar(Message::CalculateChecksum);
    assert_eq!(soma(&cena), Some(Checksum::None));
    assert!(cena.files.hashing.is_none());
}

#[test]
fn fechar_cancela_e_resultado_atrasado_e_ignorado() {
    let mut cena = cena();
    propriedades(&mut cena, "a.txt");
    cena.mandar(Message::CalculateChecksum);
    assert_eq!(soma(&cena), Some(Checksum::Calculating));
    let Some((pedido, cancelado)) = cena
        .files
        .hashing
        .as_ref()
        .map(|work| (work.request, work.cancel.clone()))
    else {
        panic!("o calculo deveria ter comecado")
    };
    cena.mandar(Message::Escape);
    assert!(cancelado.load(std::sync::atomic::Ordering::SeqCst));
    propriedades(&mut cena, "a.txt");
    cena.mandar(Message::Checksummed(pedido, Ok("velho".to_owned())));
    assert_eq!(soma(&cena), Some(Checksum::Available));
}

#[test]
fn falha_de_leitura_aparece_no_lugar_do_checksum() {
    let mut cena = cena();
    propriedades(&mut cena, "a.txt");
    assert!(fs::remove_file(cena.work().join("a.txt")).is_ok());
    cena.concluir(Message::CalculateChecksum);
    assert!(matches!(soma(&cena), Some(Checksum::Failed(_))));
}
