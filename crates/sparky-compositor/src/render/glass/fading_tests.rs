use smithay::utils::{Logical, Point, Rectangle};

use super::fading::shrunk;

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rectangle<i32, Logical> {
    Rectangle::new((x, y).into(), (width, height).into())
}

#[test]
fn a_area_encolhe_em_volta_do_centro() {
    let center = Point::<i32, Logical>::from((500, 400));
    assert_eq!(
        shrunk(rect(100, 200, 800, 400), center, 0.95),
        rect(120, 210, 760, 380)
    );
}

#[test]
fn no_tamanho_cheio_nada_muda() {
    let center = Point::<i32, Logical>::from((500, 400));
    assert_eq!(
        shrunk(rect(100, 200, 800, 400), center, 1.0),
        rect(100, 200, 800, 400)
    );
}
