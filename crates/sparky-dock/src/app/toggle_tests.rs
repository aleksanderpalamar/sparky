use std::cell::RefCell;
use std::rc::Rc;

use sparky_ipc::{GlassRect, Toggle};

use super::message::Message;
use super::state::Dock;
use super::test_support::{Memory, Started, dock};
use super::update::update;
use crate::domain::layout::Geometry;
use crate::domain::presence::Seen;
use crate::domain::support::app;
use crate::ports::Toggler;

type Asked = Rc<RefCell<Vec<(Vec<u64>, GlassRect)>>>;

#[derive(Clone)]
struct Fake {
    answer: Result<Toggle, String>,
    asked: Asked,
}

impl Toggler for Fake {
    fn toggle(&self, windows: Vec<u64>, icon: GlassRect) -> Result<Toggle, String> {
        self.asked.borrow_mut().push((windows, icon));
        self.answer.clone()
    }
}

fn preparado(answer: Result<Toggle, String>, janelas: Vec<Seen>) -> (Dock, Started, Fake) {
    let started = Started::default();
    let memory = Memory::default();
    *memory.stored.borrow_mut() = Some(vec!["firefox".to_owned(), "sparky-terminal".to_owned()]);
    let mut dock = dock(&memory, &started, Vec::new());
    let _ = update(
        &mut dock,
        Message::Catalog(vec![
            app("firefox", "Firefox"),
            app("sparky-terminal", "Terminal"),
        ]),
    );
    dock.surface = Some(Geometry {
        size: (800, 300),
        zone: 0,
    });
    dock.windows = janelas;
    let fake = Fake {
        answer,
        asked: Rc::default(),
    };
    dock.attach_toggler(Box::new(fake.clone()));
    (dock, started, fake)
}

fn janela(id: u64, app_id: &str) -> Seen {
    Seen {
        id,
        origin: sparky_xdg::origin::Origin::Native,
        app_id: app_id.to_owned(),
        focused: false,
        visible: true,
    }
}

#[test]
fn app_aberto_minimiza_em_vez_de_abrir_outra_janela() {
    let janelas = vec![
        janela(4, "firefox"),
        janela(9, "sparky-terminal"),
        janela(6, "firefox"),
    ];
    let (mut dock, started, fake) = preparado(Ok(Toggle::Minimized), janelas);
    let _ = update(&mut dock, Message::Start("firefox".to_owned()));
    assert!(started.0.borrow().is_empty());
    let pedidos = fake.asked.borrow();
    assert_eq!(pedidos.len(), 1);
    assert_eq!(pedidos[0].0, vec![4, 6]);
    assert!(pedidos[0].1.width > 0);
}

#[test]
fn app_aberto_so_em_outra_area_abre_normalmente() {
    let (mut dock, started, _) = preparado(Ok(Toggle::Absent), vec![janela(4, "firefox")]);
    let _ = update(&mut dock, Message::Start("firefox".to_owned()));
    assert_eq!(started.0.borrow().len(), 1);
}

#[test]
fn app_fechado_abre_sem_perguntar_ao_compositor() {
    let (mut dock, started, fake) = preparado(Ok(Toggle::Minimized), Vec::new());
    let _ = update(&mut dock, Message::Start("firefox".to_owned()));
    assert_eq!(started.0.borrow().len(), 1);
    assert!(fake.asked.borrow().is_empty());
}

#[test]
fn compositor_que_nao_entende_o_pedido_mantem_o_comportamento_antigo() {
    let (mut dock, started, _) = preparado(
        Err("pedido desconhecido".to_owned()),
        vec![janela(4, "firefox")],
    );
    let _ = update(&mut dock, Message::Start("firefox".to_owned()));
    assert_eq!(started.0.borrow().len(), 1);
}
