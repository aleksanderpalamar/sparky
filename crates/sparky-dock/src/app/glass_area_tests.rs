use iced::Point;
use sparky_ipc::{GlassArea, GlassRect};

use super::message::Message;
use super::state::Dock;
use super::test_support::{Board, Memory, Parado, Started};
use super::update::update;
use crate::domain::layout::Layout;
use crate::domain::magnify::targets;
use crate::domain::support::{app, ids};

const APPS: [&str; 4] = ["a", "b", "c", "d"];

fn ready(board: &Board) -> Dock {
    let memory = Memory::default();
    *memory.stored.borrow_mut() = Some(ids(&APPS));
    let mut dock = Dock::new(
        sparky_theme::Skin::default(),
        Box::new(memory),
        Box::new(Started::default()),
        Box::new(board.clone()),
        std::sync::Arc::new(Parado),
    );
    let catalog = APPS.iter().map(|id| app(id, id)).collect();
    let _ = update(&mut dock, Message::Catalog(catalog));
    dock
}

fn announced(board: &Board) -> Option<GlassRect> {
    match board.0.borrow().last() {
        Some(GlassArea::Rects { rects, .. }) => rects.first().copied(),
        _ => None,
    }
}

fn surface(dock: &Dock) -> f32 {
    dock.surface.map_or(0.0, |frame| frame.size.0 as f32)
}

fn settle(dock: &mut Dock) {
    let start = std::time::Instant::now();
    for frame in 0..120 {
        let now = start + std::time::Duration::from_millis(16 * frame);
        let _ = update(dock, Message::Frame(now));
    }
}

fn expected(width: f32, surface: f32) -> (i32, i32) {
    let width = width.ceil() as i32;
    (width, (surface as i32 - width) / 2)
}

#[test]
fn em_repouso_o_vidro_anunciado_cobre_a_bandeja_inteira() {
    let board = Board::default();
    let dock = ready(&board);
    let layout = Layout::new(64);
    let Some(vidro) = announced(&board) else {
        panic!("o dock deveria anunciar o vidro");
    };
    assert_eq!(layout.width(APPS.len()), 483.0);
    assert_eq!(
        (vidro.width, vidro.x),
        expected(layout.width(APPS.len()), surface(&dock))
    );
}

#[test]
fn com_o_mais_ampliado_o_vidro_acompanha_as_bordas_da_bandeja() {
    let board = Board::default();
    let mut dock = ready(&board);
    let layout = Layout::new(64);
    let centers = layout.centers(APPS.len(), surface(&dock));
    let Some(&mais) = centers.last() else {
        panic!("deveria haver o centro do mais");
    };
    let _ = update(&mut dock, Message::Hover(true));
    let _ = update(&mut dock, Message::Pointer(Point::new(mais, 60.0)));
    settle(&mut dock);
    let escalas = targets(Some(mais), &centers, layout.slot + layout.gap());
    let largura = layout.tray_width(&escalas);
    assert!(largura > layout.width(APPS.len()));
    let Some(vidro) = announced(&board) else {
        panic!("o dock deveria anunciar o vidro");
    };
    assert_eq!((vidro.width, vidro.x), expected(largura, surface(&dock)));
}
