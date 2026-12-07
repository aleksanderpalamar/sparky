use super::entry::{Kind, entry};
use super::listing::{Hidden, Listing};

fn cinco() -> Listing {
    let items = ["a", "b", "c", "d", "e"].map(|name| entry(name, Kind::File));
    Listing::new(items.to_vec(), Hidden::Concealed)
}

fn marcados(listing: &Listing) -> Vec<String> {
    let mut nomes = listing.chosen();
    nomes.sort();
    nomes
}

#[test]
fn estender_marca_do_cursor_ate_o_destino() {
    let mut listing = cinco();
    listing.select(1);
    listing.extend_to(3);
    assert_eq!(marcados(&listing), ["b", "c", "d"]);
    assert_eq!(listing.cursor(), Some(3));
}

#[test]
fn estender_de_novo_parte_da_mesma_ancora_e_pode_inverter() {
    let mut listing = cinco();
    listing.select(2);
    listing.extend_to(4);
    listing.extend_to(0);
    assert_eq!(marcados(&listing), ["a", "b", "c"]);
}

#[test]
fn mover_sem_estender_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(0);
    listing.extend_to(1);
    listing.select(3);
    listing.extend_to(4);
    assert_eq!(marcados(&listing), ["d", "e"]);
}

#[test]
fn limpar_marcas_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(0);
    listing.extend_to(2);
    listing.clear_marks();
    listing.extend_to(3);
    assert_eq!(marcados(&listing), ["c", "d"]);
}

#[test]
fn ancora_sobrevive_a_releitura_pelo_nome() {
    let mut listing = cinco();
    listing.select(1);
    listing.extend_to(2);
    let novos = ["0", "a", "b", "c", "d", "e"].map(|name| entry(name, Kind::File));
    listing.replace(novos.to_vec());
    listing.extend_to(4);
    assert_eq!(marcados(&listing), ["b", "c", "d"]);
}

#[test]
fn estender_fora_da_lista_nao_muda_nada() {
    let mut listing = cinco();
    listing.select(1);
    listing.extend_to(9);
    assert!(listing.chosen() == ["b"]);
    assert_eq!(listing.marked_count(), 0);
}

#[test]
fn lote_novo_da_busca_nao_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(0);
    listing.extend_to(1);
    listing.extend(vec![entry("f", Kind::File)]);
    listing.extend_to(2);
    assert_eq!(marcados(&listing), ["a", "b", "c"]);
}

#[test]
fn podar_resultados_nao_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(0);
    listing.extend_to(1);
    listing.retain(|item| item.name != "e");
    listing.extend_to(2);
    assert_eq!(marcados(&listing), ["a", "b", "c"]);
}

#[test]
fn reordenar_ou_mostrar_ocultos_nao_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(0);
    listing.extend_to(1);
    listing.toggle_hidden();
    listing.set_order(listing.order());
    listing.extend_to(2);
    assert_eq!(marcados(&listing), ["a", "b", "c"]);
}

#[test]
fn podar_o_item_ancora_solta_a_ancora() {
    let mut listing = cinco();
    listing.select(1);
    listing.extend_to(2);
    listing.retain(|item| item.name != "b");
    listing.extend_to(2);
    assert_eq!(marcados(&listing), ["c", "d"]);
}

#[test]
fn estender_sem_selecao_comeca_no_proprio_destino() {
    let mut listing = cinco();
    listing.extend_to(2);
    assert_eq!(marcados(&listing), ["c"]);
    assert_eq!(listing.cursor(), Some(2));
}
