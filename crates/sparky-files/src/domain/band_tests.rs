use super::band::{Area, Cells, covered};

const GRADE: Cells = Cells {
    columns: 3,
    width: 100.0,
    height: 80.0,
    gap: 10.0,
    top: 0,
};

fn area(x0: f32, y0: f32, x1: f32, y1: f32) -> Area {
    Area::between((x0, y0), (x1, y1))
}

#[test]
fn o_retangulo_marca_as_celulas_que_toca() {
    assert_eq!(
        covered(GRADE, area(50.0, 40.0, 150.0, 120.0), 9),
        [0, 1, 3, 4]
    );
}

#[test]
fn a_direcao_do_arrasto_nao_importa() {
    assert_eq!(
        covered(GRADE, area(150.0, 120.0, 50.0, 40.0), 9),
        covered(GRADE, area(50.0, 40.0, 150.0, 120.0), 9)
    );
}

#[test]
fn o_vao_entre_celulas_nao_marca_nada() {
    assert!(covered(GRADE, area(102.0, 0.0, 108.0, 300.0), 9).is_empty());
    assert!(covered(GRADE, area(0.0, 82.0, 300.0, 88.0), 9).is_empty());
}

#[test]
fn fora_da_grade_e_alem_do_ultimo_item_nao_conta() {
    assert_eq!(covered(GRADE, area(-50.0, -50.0, 5.0, 5.0), 9), [0]);
    assert_eq!(
        covered(GRADE, area(0.0, 0.0, 900.0, 900.0), 5),
        [0, 1, 2, 3, 4]
    );
    assert!(covered(GRADE, area(400.0, 0.0, 500.0, 50.0), 9).is_empty());
}

#[test]
fn a_rolagem_desloca_as_linhas() {
    let rolada = Cells { top: 2, ..GRADE };
    assert_eq!(covered(rolada, area(0.0, 0.0, 50.0, 50.0), 12), [6]);
}

#[test]
fn a_lista_tem_uma_coluna_sem_vao() {
    let lista = Cells {
        columns: 1,
        width: 600.0,
        height: 30.0,
        gap: 0.0,
        top: 0,
    };
    assert_eq!(covered(lista, area(10.0, 35.0, 20.0, 95.0), 10), [1, 2, 3]);
}
