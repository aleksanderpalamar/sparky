use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use sparky_resources::neural::{Hybrid, Shape};

struct Counting;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    static LIVE: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

fn grow(size: usize) {
    ALLOCATIONS.set(ALLOCATIONS.get() + 1);
    LIVE.set(LIVE.get() + size);
    PEAK.set(PEAK.get().max(LIVE.get()));
}

fn shrink(size: usize) {
    LIVE.set(LIVE.get().saturating_sub(size));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grow(layout.size());
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        shrink(layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const SHAPE: Shape = Shape {
    steps: 15,
    context: 37,
    memory: 32,
    hidden: 32,
    outputs: 14,
};

#[derive(Debug, PartialEq, Eq)]
struct Usage {
    allocations: usize,
    peak: usize,
}

fn usage(model: &Hybrid, steps: usize) -> Usage {
    let window = vec![vec![0.25; SHAPE.steps]; steps];
    let context = vec![0.5; SHAPE.context];
    ALLOCATIONS.set(0);
    LIVE.set(0);
    PEAK.set(0);
    let output = model.predict(&window, &context);
    let measured = Usage {
        allocations: ALLOCATIONS.get(),
        peak: PEAK.get(),
    };
    drop(output);
    measured
}

#[test]
fn a_previsao_usa_memoria_auxiliar_que_nao_cresce_com_a_janela() {
    let model = Hybrid::new(SHAPE, 7);
    assert_eq!(usage(&model, 4), usage(&model, 64));
}
