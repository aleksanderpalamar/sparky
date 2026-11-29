use std::fs;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::properties::Contents;

fn propriedades(cena: &mut Cena) {
    cena.mandar(Message::Key(Key::Named(Named::Enter), Modifiers::ALT));
}

fn conteudo(cena: &Cena) -> Option<Contents> {
    cena.files.details.as_ref().map(|details| details.contents)
}

#[test]
fn pasta_mostra_contando_e_depois_itens_e_tamanho() {
    let mut cena = Cena::nova();
    assert!(fs::write(cena.work().join("Fotos/a.jpg"), "1234").is_ok());
    cena.files.listing.select_name("Fotos");
    propriedades(&mut cena);
    assert_eq!(conteudo(&cena), Some(Contents::Counting));
    let Some(pedido) = cena.files.measure.as_ref().map(|measure| measure.request) else {
        panic!("a contagem deveria ter começado")
    };
    let contado = Contents::Counted {
        items: 1,
        bytes: 4,
        partial: false,
    };
    cena.mandar(Message::Measured(pedido, contado));
    assert_eq!(conteudo(&cena), Some(contado));
}

#[test]
fn a_contagem_roda_de_verdade_fora_da_interface() {
    let mut cena = Cena::nova();
    assert!(fs::write(cena.work().join("Fotos/a.jpg"), "1234").is_ok());
    cena.files.listing.select_name("Fotos");
    cena.concluir(Message::Key(Key::Named(Named::Enter), Modifiers::ALT));
    assert_eq!(
        conteudo(&cena),
        Some(Contents::Counted {
            items: 1,
            bytes: 4,
            partial: false
        })
    );
}

#[test]
fn resultado_de_outra_selecao_e_descartado() {
    let mut cena = Cena::nova();
    assert!(fs::create_dir(cena.work().join("Musica")).is_ok());
    cena.files.refresh();
    cena.files.listing.select_name("Fotos");
    propriedades(&mut cena);
    let antigo = cena
        .files
        .measure
        .as_ref()
        .map_or(0, |measure| measure.request);
    cena.mandar(Message::ContextDismiss);
    cena.files.listing.select_name("Musica");
    propriedades(&mut cena);
    let velho = Contents::Counted {
        items: 99,
        bytes: 99,
        partial: false,
    };
    cena.mandar(Message::Measured(antigo, velho));
    assert_eq!(conteudo(&cena), Some(Contents::Counting));
}

#[test]
fn fechar_cancela_e_ignora_o_resultado_atrasado() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("Fotos");
    propriedades(&mut cena);
    let Some((pedido, cancelado)) = cena
        .files
        .measure
        .as_ref()
        .map(|measure| (measure.request, measure.cancel.clone()))
    else {
        panic!("a contagem deveria ter começado")
    };
    cena.mandar(Message::Escape);
    assert!(cena.files.details.is_none());
    assert!(cancelado.load(std::sync::atomic::Ordering::SeqCst));
    cena.mandar(Message::Measured(pedido, Contents::Denied));
    assert!(cena.files.details.is_none());
}

#[test]
fn varios_marcados_mostram_o_resumo_da_selecao() {
    let mut cena = Cena::nova();
    for nome in ["Fotos", "a.txt"] {
        cena.files.listing.select_name(nome);
        cena.files.listing.toggle_mark();
    }
    propriedades(&mut cena);
    let resumo = cena
        .files
        .details
        .as_ref()
        .map(|details| (details.selected, details.contents));
    assert_eq!(resumo, Some((2, Contents::Counting)));
}

#[test]
fn arquivo_mostra_datas_e_nao_conta_conteudo() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    propriedades(&mut cena);
    let Some(details) = cena.files.details.as_ref() else {
        panic!("as propriedades deveriam abrir")
    };
    assert!(details.modified.is_some());
    assert!(details.accessed.is_some());
    assert_eq!(details.contents, Contents::None);
    assert!(cena.files.measure.is_none());
}
