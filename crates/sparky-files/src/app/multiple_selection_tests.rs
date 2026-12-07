use iced::keyboard::Modifiers;
use iced::{Point, Rectangle, Size};

use super::message::Message;
use super::test_scene::Cena;

fn indice(cena: &Cena, nome: &str) -> usize {
    cena.files
        .listing
        .visible()
        .position(|entry| entry.name == nome)
        .unwrap_or(usize::MAX)
}

fn clicar(cena: &mut Cena, nome: &str) {
    let posicao = indice(cena, nome);
    cena.mandar(Message::Pointer(Point::new(10.0, 10.0)));
    cena.mandar(Message::Clicked(posicao));
    cena.mandar(Message::Released);
}

fn escolha(cena: &Cena) -> Vec<String> {
    let mut nomes = cena.files.listing.chosen();
    nomes.sort();
    nomes
}

fn arrastar_no_vazio(cena: &mut Cena, de: Point, ate: Point) {
    cena.mandar(Message::Resized(Size::new(1200.0, 800.0)));
    cena.mandar(Message::AreaMoved(de));
    cena.mandar(Message::BandPress);
    cena.mandar(Message::AreaMoved(ate));
}

#[test]
fn ctrl_clique_junta_os_itens_na_selecao() {
    let mut cena = Cena::nova();
    clicar(&mut cena, "a.txt");
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    clicar(&mut cena, "Fotos");
    assert_eq!(escolha(&cena), ["Fotos", "a.txt"]);
}

#[test]
fn ctrl_clique_de_novo_tira_o_item() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    clicar(&mut cena, "a.txt");
    clicar(&mut cena, "Fotos");
    clicar(&mut cena, "a.txt");
    assert_eq!(escolha(&cena), ["Fotos"]);
}

#[test]
fn clique_simples_desfaz_a_selecao_multipla() {
    let mut cena = Cena::nova();
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    clicar(&mut cena, "a.txt");
    clicar(&mut cena, "Fotos");
    cena.mandar(Message::Modifiers(Modifiers::empty()));
    clicar(&mut cena, "Fotos");
    assert_eq!(escolha(&cena), ["Fotos"]);
}

#[test]
fn arrastar_no_espaco_vazio_seleciona_os_itens_tocados() {
    let mut cena = Cena::nova();
    arrastar_no_vazio(&mut cena, Point::new(2.0, 2.0), Point::new(900.0, 600.0));
    assert_eq!(escolha(&cena), ["Fotos", "a.txt"]);
    cena.mandar(Message::AreaMoved(Point::new(3.0, 3.0)));
    assert!(escolha(&cena).is_empty());
}

#[test]
fn soltar_o_botao_encerra_o_retangulo() {
    let mut cena = Cena::nova();
    arrastar_no_vazio(&mut cena, Point::new(2.0, 2.0), Point::new(900.0, 600.0));
    cena.mandar(Message::Released);
    cena.mandar(Message::AreaMoved(Point::new(3.0, 3.0)));
    assert_eq!(escolha(&cena), ["Fotos", "a.txt"]);
}

#[test]
fn com_ctrl_o_retangulo_soma_a_selecao_que_existia() {
    let mut cena = Cena::nova();
    clicar(&mut cena, "a.txt");
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    arrastar_no_vazio(&mut cena, Point::new(2.0, 2.0), Point::new(3.0, 3.0));
    assert_eq!(escolha(&cena), ["a.txt"]);
}

#[test]
fn clicar_no_espaco_vazio_limpa_a_selecao() {
    let mut cena = Cena::nova();
    clicar(&mut cena, "a.txt");
    arrastar_no_vazio(&mut cena, Point::new(2.0, 2.0), Point::new(2.0, 2.0));
    cena.mandar(Message::Released);
    assert!(escolha(&cena).is_empty());
}

#[test]
fn o_retangulo_aparece_do_ponto_inicial_ao_ponteiro_e_some_ao_soltar() {
    let mut cena = Cena::nova();
    assert_eq!(cena.files.banding.rectangle(), None);
    arrastar_no_vazio(&mut cena, Point::new(300.0, 200.0), Point::new(100.0, 50.0));
    assert_eq!(
        cena.files.banding.rectangle(),
        Some(Rectangle::new(
            Point::new(100.0, 50.0),
            Size::new(200.0, 150.0)
        ))
    );
    cena.mandar(Message::Released);
    assert_eq!(cena.files.banding.rectangle(), None);
}

#[test]
fn ctrl_clique_no_item_do_clique_simples_tira_ele_de_uma_vez() {
    let mut cena = Cena::nova();
    clicar(&mut cena, "a.txt");
    cena.mandar(Message::Modifiers(Modifiers::CTRL));
    clicar(&mut cena, "a.txt");
    assert!(escolha(&cena).is_empty());
}
