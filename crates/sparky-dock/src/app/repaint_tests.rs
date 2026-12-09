use std::sync::atomic::{AtomicUsize, Ordering};

use crate::ports::Painter;

#[derive(Default)]
struct Pintor {
    vezes: AtomicUsize,
    falha: bool,
}

impl Painter for Pintor {
    fn paint(&self) -> Result<(), String> {
        self.vezes.fetch_add(1, Ordering::SeqCst);
        match self.falha {
            true => Err("sem sparky-icons".to_owned()),
            false => Ok(()),
        }
    }
}

#[test]
fn refaz_a_arte_antes_de_procurar_os_icones_mesmo_se_falhar() {
    let sem_apps = crate::adapters::icons::resolve(&[]).len();
    let pintor = Pintor::default();
    assert_eq!(super::artwork::repainted(&pintor, &[]).len(), sem_apps);
    assert_eq!(pintor.vezes.load(Ordering::SeqCst), 1);
    let quebrado = Pintor {
        falha: true,
        ..Pintor::default()
    };
    assert_eq!(super::artwork::repainted(&quebrado, &[]).len(), sem_apps);
    assert_eq!(quebrado.vezes.load(Ordering::SeqCst), 1);
}
