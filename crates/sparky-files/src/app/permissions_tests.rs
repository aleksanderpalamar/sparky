use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};

use super::message::Message;
use super::test_scene::Cena;
use crate::domain::permissions::{Access, Bit, Class, State, state};

fn modo(caminho: &Path) -> u32 {
    fs::metadata(caminho).map_or(0, |meta| meta.permissions().mode() & 0o7777)
}

fn definir(caminho: &Path, modo: u32) {
    assert!(fs::set_permissions(caminho, fs::Permissions::from_mode(modo)).is_ok());
}

fn propriedades(cena: &mut Cena) {
    cena.mandar(Message::Key(Key::Named(Named::Enter), Modifiers::ALT));
}

fn estado(cena: &Cena, bit: Bit) -> Option<State> {
    let details = cena.files.details.as_ref()?;
    let modos: Vec<u32> = details.modes.iter().map(|(_, modo)| *modo).collect();
    Some(state(&modos, bit))
}

const DONO_EXECUTA: Bit = Bit {
    class: Class::Owner,
    access: Access::Execute,
};
const GRUPO_ESCREVE: Bit = Bit {
    class: Class::Group,
    access: Access::Write,
};

#[test]
fn alternar_um_bit_muda_o_arquivo_e_o_painel() {
    let mut cena = Cena::nova();
    let arquivo = cena.work().join("a.txt");
    definir(&arquivo, 0o644);
    cena.files.listing.select_name("a.txt");
    propriedades(&mut cena);
    assert_eq!(estado(&cena, DONO_EXECUTA), Some(State::Off));
    cena.mandar(Message::TogglePermission(DONO_EXECUTA));
    assert_eq!(modo(&arquivo), 0o744);
    assert_eq!(estado(&cena, DONO_EXECUTA), Some(State::On));
    assert_eq!(
        cena.files
            .details
            .as_ref()
            .map(|details| details.permissions),
        Some(0o744)
    );
    cena.mandar(Message::TogglePermission(DONO_EXECUTA));
    assert_eq!(modo(&arquivo), 0o644);
}

#[test]
fn selecao_mista_mostra_misto_e_alternar_liga_em_todos() {
    let mut cena = Cena::nova();
    let a = cena.work().join("a.txt");
    let b = cena.work().join("b.txt");
    assert!(fs::write(&b, "b").is_ok());
    definir(&a, 0o644);
    definir(&b, 0o664);
    cena.files.refresh();
    for nome in ["a.txt", "b.txt"] {
        cena.files.listing.select_name(nome);
        cena.files.listing.toggle_mark();
    }
    propriedades(&mut cena);
    assert_eq!(estado(&cena, GRUPO_ESCREVE), Some(State::Mixed));
    cena.mandar(Message::TogglePermission(GRUPO_ESCREVE));
    assert_eq!((modo(&a), modo(&b)), (0o664, 0o664));
    assert_eq!(estado(&cena, GRUPO_ESCREVE), Some(State::On));
}

#[test]
fn falha_ao_mudar_avisa_e_nao_finge_sucesso() {
    let mut cena = Cena::nova();
    cena.files.listing.select_name("a.txt");
    propriedades(&mut cena);
    assert!(fs::remove_file(cena.work().join("a.txt")).is_ok());
    cena.mandar(Message::TogglePermission(DONO_EXECUTA));
    assert!(cena.files.notice.is_some());
    assert!(
        cena.files
            .details
            .as_ref()
            .is_some_and(|details| details.modes.is_empty())
    );
}

#[test]
fn alternar_preserva_o_que_mudou_fora_com_o_painel_aberto() {
    let mut cena = Cena::nova();
    let arquivo = cena.work().join("a.txt");
    definir(&arquivo, 0o644);
    cena.files.listing.select_name("a.txt");
    propriedades(&mut cena);
    definir(&arquivo, 0o600);
    cena.mandar(Message::TogglePermission(DONO_EXECUTA));
    assert_eq!(modo(&arquivo), 0o700);
}
