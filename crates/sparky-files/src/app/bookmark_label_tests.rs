use std::fs;
use std::path::PathBuf;

use super::message::Message;
use super::state::Mode;
use super::test_scene::Cena;
use crate::adapters::bookmark_file::BookmarkFile;
use crate::domain::bookmarks::Bookmark;
use crate::domain::context::Action;
use crate::domain::tag_color::TagColor;
use crate::ports::BookmarkStore;

fn arquivo(cena: &Cena) -> PathBuf {
    cena.dir.path().join("config/sparky/bookmarks")
}

fn com_marcadores(nomes: &[&str]) -> Cena {
    let mut cena = Cena::nova();
    let lista: Vec<_> = nomes
        .iter()
        .map(|nome| {
            let pasta = cena.work().join(nome);
            assert!(fs::create_dir_all(&pasta).is_ok());
            Bookmark {
                color: Some(TagColor::Green),
                ..Bookmark::local(pasta)
            }
        })
        .collect();
    assert!(BookmarkFile::new(arquivo(&cena)).save(&lista).is_ok());
    cena.mandar(Message::Tick);
    cena
}

fn gravados(cena: &Cena) -> Vec<(String, Option<TagColor>)> {
    BookmarkFile::new(arquivo(cena))
        .load()
        .unwrap_or_default()
        .iter()
        .map(|marcador| (marcador.name(), marcador.color))
        .collect()
}

fn renomear(cena: &mut Cena, indice: usize, nome: &str) {
    cena.mandar(Message::ContextBookmark(indice));
    cena.mandar(Message::ContextAction(Action::RenameBookmark));
    assert!(matches!(cena.files.mode, Mode::BookmarkLabel(_)));
    cena.mandar(Message::Typed(nome.to_owned()));
    cena.mandar(Message::Submit);
}

#[test]
fn renomear_o_marcador_mantem_a_ordem_e_a_cor() {
    let mut cena = com_marcadores(&["A", "B", "C"]);
    cena.mandar(Message::ContextBookmark(1));
    cena.mandar(Message::ContextAction(Action::RenameBookmark));
    assert_eq!(cena.files.input, "B");
    cena.mandar(Message::Typed("Projetos".to_owned()));
    cena.mandar(Message::Submit);
    let verde = Some(TagColor::Green);
    let esperado =
        [("A", verde), ("Projetos", verde), ("C", verde)].map(|(nome, cor)| (nome.to_owned(), cor));
    assert_eq!(gravados(&cena), esperado);
}

#[test]
fn nome_vazio_volta_ao_nome_da_pasta() {
    let mut cena = com_marcadores(&["A"]);
    renomear(&mut cena, 0, "Outro");
    renomear(&mut cena, 0, "   ");
    assert_eq!(gravados(&cena), [("A".to_owned(), Some(TagColor::Green))]);
}

#[test]
fn esc_nao_muda_o_marcador() {
    let mut cena = com_marcadores(&["A"]);
    cena.mandar(Message::ContextBookmark(0));
    cena.mandar(Message::ContextAction(Action::RenameBookmark));
    cena.mandar(Message::Typed("Outro".to_owned()));
    cena.mandar(Message::Escape);
    assert_eq!(gravados(&cena), [("A".to_owned(), Some(TagColor::Green))]);
}

#[test]
fn marcador_sem_destino_fica_marcado_como_indisponivel() {
    let mut cena = com_marcadores(&["A", "B"]);
    assert!(fs::remove_dir(cena.work().join("B")).is_ok());
    cena.mandar(Message::Tick);
    assert_eq!(cena.files.bookmarks.missing, [1]);
    cena.mandar(Message::BookmarkPressed(1));
    cena.mandar(Message::Released);
    assert_eq!(cena.files.location, cena.work());
    assert!(cena.files.notice.is_some());
}
