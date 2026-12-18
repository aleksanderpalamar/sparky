use super::scrollbar::{MIN_THUMB, Span, Thumb};

fn trecho(top: usize, visible: usize, total: usize) -> Span {
    Span {
        top,
        visible,
        total,
    }
}

#[test]
fn barra_mostra_quanto_da_pasta_esta_a_vista_e_onde_esta() {
    assert_eq!(
        trecho(0, 10, 40).thumb(100.0),
        Some(Thumb {
            offset: 0.0,
            length: 25.0
        })
    );
    assert_eq!(
        trecho(30, 10, 40).thumb(100.0),
        Some(Thumb {
            offset: 75.0,
            length: 25.0
        })
    );
}

#[test]
fn pasta_que_cabe_na_tela_nao_tem_barra() {
    assert_eq!(trecho(0, 10, 10).thumb(100.0), None);
    assert_eq!(trecho(0, 10, 3).thumb(100.0), None);
}

#[test]
fn pasta_enorme_ainda_tem_barra_que_da_para_pegar() {
    let barra = trecho(0, 10, 100_000).thumb(500.0);
    assert_eq!(barra.map(|barra| barra.length), Some(MIN_THUMB));
}

#[test]
fn arrastar_a_barra_escolhe_a_linha_do_topo() {
    let pasta = trecho(0, 10, 40);
    assert_eq!(pasta.top_at(100.0, 0.0), 0);
    assert_eq!(pasta.top_at(100.0, 37.5), 15);
    assert_eq!(pasta.top_at(100.0, 75.0), 30);
    assert_eq!(pasta.top_at(100.0, 400.0), 30);
    assert_eq!(pasta.top_at(100.0, -50.0), 0);
}
