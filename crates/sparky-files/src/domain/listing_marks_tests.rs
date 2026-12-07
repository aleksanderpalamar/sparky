use super::entry::{Kind, entry};
use super::listing::{Hidden, Listing};

fn cinco() -> Listing {
    let items = ["a", "b", "c", "d", "e"].map(|name| entry(name, Kind::File));
    Listing::new(items.to_vec(), Hidden::Concealed)
}

fn escolha(listing: &Listing) -> Vec<String> {
    let mut nomes = listing.chosen();
    nomes.sort();
    nomes
}

#[test]
fn ctrl_clique_soma_o_selecionado_e_o_novo_item() {
    let mut listing = cinco();
    listing.select(0);
    listing.toggle_at(2);
    assert_eq!(escolha(&listing), ["a", "c"]);
    listing.toggle_at(4);
    assert_eq!(escolha(&listing), ["a", "c", "e"]);
    assert_eq!(listing.cursor(), Some(4));
}

#[test]
fn ctrl_clique_num_marcado_tira_ele_da_selecao() {
    let mut listing = cinco();
    listing.toggle_at(1);
    listing.toggle_at(3);
    listing.toggle_at(1);
    assert_eq!(escolha(&listing), ["d"]);
    assert_eq!(listing.cursor(), None);
}

#[test]
fn ctrl_clique_sem_selecao_marca_so_o_item() {
    let mut listing = cinco();
    listing.toggle_at(2);
    assert_eq!(escolha(&listing), ["c"]);
}

#[test]
fn clique_simples_fora_da_selecao_fica_so_com_o_item() {
    let mut listing = cinco();
    listing.toggle_at(1);
    listing.toggle_at(3);
    listing.pick(4);
    assert_eq!(escolha(&listing), ["e"]);
    assert_eq!(listing.marked_count(), 0);
}

#[test]
fn clique_simples_num_marcado_mantem_o_grupo_ate_soltar() {
    let mut listing = cinco();
    listing.toggle_at(1);
    listing.toggle_at(3);
    listing.pick(1);
    assert_eq!(escolha(&listing), ["b", "d"]);
    listing.collapse(1);
    assert_eq!(escolha(&listing), ["b"]);
}

#[test]
fn desmarcar_tudo_deixa_sem_selecao() {
    let mut listing = cinco();
    listing.toggle_at(1);
    listing.toggle_at(3);
    listing.deselect();
    assert_eq!(listing.cursor(), None);
    assert!(listing.chosen().is_empty());
}

#[test]
fn o_retangulo_soma_a_base_e_refaz_a_cada_movimento() {
    let mut listing = cinco();
    listing.toggle_at(0);
    let base = listing.marked();
    listing.band(&base, &[2, 3]);
    assert_eq!(escolha(&listing), ["a", "c", "d"]);
    listing.band(&base, &[3]);
    assert_eq!(escolha(&listing), ["a", "d"]);
    listing.band(&Default::default(), &[]);
    assert!(listing.chosen().is_empty());
}

#[test]
fn o_destaque_vale_para_o_cursor_e_para_os_marcados() {
    let mut listing = cinco();
    assert!(!listing.is_chosen(0));
    listing.toggle_at(1);
    listing.toggle_at(3);
    assert!(listing.is_chosen(1));
    assert!(listing.is_chosen(3));
    assert!(!listing.is_chosen(2));
    listing.select(4);
    assert!(listing.is_chosen(4));
}

#[test]
fn ctrl_clique_no_item_do_clique_simples_tira_ele_da_selecao() {
    let mut listing = cinco();
    listing.select(2);
    listing.toggle_at(2);
    assert!(listing.chosen().is_empty());
    assert_eq!(listing.cursor(), None);
}
