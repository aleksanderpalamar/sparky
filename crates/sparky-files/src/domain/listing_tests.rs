use crate::domain::entry::{Kind, entry};
use crate::domain::listing::{Hidden, Listing};

fn pasta() -> Listing {
    Listing::new(
        vec![
            entry("notas.txt", Kind::File),
            entry(".config", Kind::Directory),
            entry("Fotos", Kind::Directory),
            entry("arquivo.pdf", Kind::File),
        ],
        Hidden::Concealed,
    )
}

fn nomes(listing: &Listing) -> Vec<&str> {
    listing.visible().map(|entry| entry.name.as_str()).collect()
}

fn selecionado(listing: &Listing) -> Option<&str> {
    listing.selected().map(|entry| entry.name.as_str())
}

#[test]
fn uma_pasta_aberta_comeca_sem_nada_selecionado() {
    let listing = pasta();
    assert_eq!(listing.cursor(), None);
    assert_eq!(selecionado(&listing), None);
    assert!(listing.chosen().is_empty());
}

#[test]
fn a_primeira_seta_seleciona_o_primeiro_item() {
    let mut listing = pasta();
    listing.move_by(1);
    assert_eq!(selecionado(&listing), Some("Fotos"));
    let mut listing = pasta();
    listing.move_by(-1);
    assert_eq!(selecionado(&listing), Some("Fotos"));
}

#[test]
fn esconde_os_ocultos_e_mostra_quando_pedido_mantendo_a_selecao() {
    let mut listing = pasta();
    assert_eq!(nomes(&listing), ["Fotos", "arquivo.pdf", "notas.txt"]);
    listing.select(1);
    listing.toggle_hidden();
    assert_eq!(
        nomes(&listing),
        [".config", "Fotos", "arquivo.pdf", "notas.txt"]
    );
    assert_eq!(selecionado(&listing), Some("arquivo.pdf"));
}

#[test]
fn o_cursor_para_nas_pontas() {
    let mut listing = pasta();
    listing.select(0);
    listing.move_by(-5);
    assert_eq!(listing.cursor(), Some(0));
    listing.move_by(50);
    assert_eq!(selecionado(&listing), Some("notas.txt"));
    listing.first();
    assert_eq!(selecionado(&listing), Some("Fotos"));
    listing.last();
    assert_eq!(selecionado(&listing), Some("notas.txt"));
}

#[test]
fn o_filtro_ignora_caixa_e_volta_o_cursor_ao_comeco() {
    let mut listing = pasta();
    listing.last();
    listing.set_filter("ARQ");
    assert_eq!(nomes(&listing), ["arquivo.pdf"]);
    assert_eq!(listing.cursor(), Some(0));
    listing.set_filter("");
    assert_eq!(listing.len(), 3);
    assert_eq!(listing.cursor(), None);
}

#[test]
fn garantir_selecao_so_escolhe_o_primeiro_quando_nada_esta_selecionado() {
    let mut listing = pasta();
    listing.ensure_selection();
    assert_eq!(selecionado(&listing), Some("Fotos"));
    listing.select(2);
    listing.ensure_selection();
    assert_eq!(selecionado(&listing), Some("notas.txt"));
    let mut vazia = Listing::new(Vec::new(), Hidden::Concealed);
    vazia.ensure_selection();
    assert_eq!(vazia.cursor(), None);
}

#[test]
fn pasta_vazia_nao_tem_selecao() {
    let mut listing = Listing::new(Vec::new(), Hidden::Concealed);
    listing.move_by(1);
    listing.last();
    assert_eq!(listing.selected(), None);
    assert!(listing.chosen().is_empty());
}

#[test]
fn sem_marcas_a_escolha_e_o_selecionado() {
    let mut listing = pasta();
    listing.select(2);
    assert_eq!(listing.chosen(), ["notas.txt"]);
}

#[test]
fn marcar_de_novo_desmarca_e_as_marcas_viram_a_escolha() {
    let mut listing = pasta();
    listing.select(0);
    listing.toggle_mark();
    listing.move_by(2);
    listing.toggle_mark();
    assert_eq!(listing.chosen(), ["Fotos", "notas.txt"]);
    listing.toggle_mark();
    assert_eq!(listing.chosen(), ["Fotos"]);
    listing.clear_marks();
    assert_eq!(listing.marked_count(), 0);
}

#[test]
fn recarregar_mantem_a_selecao_e_descarta_marcas_que_sumiram() {
    let mut listing = pasta();
    listing.select(0);
    listing.toggle_mark();
    listing.move_by(1);
    listing.replace(vec![
        entry("arquivo.pdf", Kind::File),
        entry("novo.txt", Kind::File),
    ]);
    assert_eq!(selecionado(&listing), Some("arquivo.pdf"));
    assert_eq!(listing.marked_count(), 0);
}

#[test]
fn selecionar_pelo_nome_e_pelo_indice() {
    let mut listing = pasta();
    listing.select_name("notas.txt");
    assert_eq!(listing.cursor(), Some(2));
    listing.select(9);
    assert_eq!(listing.cursor(), Some(2));
    listing.select(1);
    assert_eq!(selecionado(&listing), Some("arquivo.pdf"));
}

#[test]
fn pendentes_seguem_a_ordem_visivel_e_aprender_preenche() {
    let pendente = |nome: &str| crate::domain::entry::Entry {
        meta: crate::domain::entry::Meta::Pending,
        ..entry(nome, Kind::File)
    };
    let mut listing = Listing::new(
        vec![pendente("b"), pendente("a"), pendente("c")],
        Hidden::Concealed,
    );
    let faltando = listing.pending(0..2);
    let nomes_faltando: Vec<&str> = faltando.iter().map(|(_, nome)| nome.as_str()).collect();
    assert_eq!(nomes_faltando, ["a", "b"]);
    let conhecido = crate::domain::entry::Meta::Known {
        size: 7,
        modified: None,
    };
    listing.learn(faltando[0].0, conhecido);
    assert_eq!(listing.get(0).and_then(|entry| entry.size()), Some(7));
    assert_eq!(listing.pending(0..3).len(), 2);
}

#[test]
fn mudar_a_ordem_reordena_e_mantem_o_selecionado() {
    use crate::domain::order::{Order, SortDirection, SortKey};
    let mut listing = pasta();
    listing.select_name("notas.txt");
    let decrescente = Order::new(SortKey::Name, SortDirection::Descending);
    listing.set_order(decrescente);
    assert_eq!(nomes(&listing), ["Fotos", "notas.txt", "arquivo.pdf"]);
    assert_eq!(selecionado(&listing), Some("notas.txt"));
    assert_eq!(listing.order(), decrescente);
    listing.replace(vec![entry("a", Kind::File), entry("b", Kind::File)]);
    assert_eq!(nomes(&listing), ["b", "a"]);
}
