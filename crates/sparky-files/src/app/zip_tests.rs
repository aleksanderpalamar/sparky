use super::message::Message;
use super::state::Mode;
use super::test_scene::Cena;

#[test]
fn compactar_com_nome_zip_cria_um_zip() {
    let mut cena = Cena::nova();
    let pasta = cena.work().join("Fotos");
    let Some(_) = cena.files.begin_archive(vec![pasta]) else {
        panic!("a compactação deveria começar")
    };
    cena.mandar(Message::Typed("Fotos.zip".to_owned()));
    assert!(matches!(cena.files.mode, Mode::Compress(_)));
    cena.concluir(Message::Submit);
    assert!(cena.work().join("Fotos.zip").exists());
    assert_eq!(cena.selecionado().as_deref(), Some("Fotos.zip"));
}

#[test]
fn extensao_sem_suporte_avisa_e_nao_cria() {
    let mut cena = Cena::nova();
    let _ = cena.files.begin_archive(vec![cena.work().join("a.txt")]);
    cena.mandar(Message::Typed("a.7z".to_owned()));
    cena.mandar(Message::Submit);
    assert!(cena.files.notice.is_some());
    assert!(!cena.work().join("a.7z").exists());
}
