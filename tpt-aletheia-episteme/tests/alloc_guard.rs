#![allow(unsafe_code)]
//! Allocation guard for the `episteme` prediction hot path.
//!
//! The prediction path (`Episteme::predict` → `Hypergraph::predict` →
//! `LatticeGraph::predict_manifest` → correction fold) is documented to perform
//! no heap allocation — it is built entirely from stack-allocated fixed-capacity
//! [`PropertyBag`]s. This test installs a process-wide counting allocator and
//! asserts that `predict` makes zero allocations across a large number of
//! invocations (after a warm-up that absorbs any one-time lazy setup).
//!
//! `unsafe_code` is permitted here only for the trivial `GlobalAlloc` shim that
//! delegates to [`System`]; the workspace-wide `unsafe-code` deny is overridden
//! locally for this one guard.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use tpt_aletheia_core::{Composition, Element, LatticeGraph, LatticeKind, PropertyKey};
use tpt_aletheia_episteme::in_memory;

static ACTIVE: AtomicBool = AtomicBool::new(false);
static COUNT: AtomicU64 = AtomicU64::new(0);

struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ACTIVE.load(Ordering::SeqCst) {
            COUNT.fetch_add(1, Ordering::SeqCst);
        }
        System.alloc(layout)
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[test]
fn predict_hot_path_allocates_nothing() {
    let mut epi = in_memory().expect("substrate");
    epi.set_correction(Element::Carbon, PropertyKey::ThermalConductivity, 0.96)
        .expect("correction");
    epi.set_correction(Element::Silicon, PropertyKey::TensileStrength, 1.1)
        .expect("correction");

    let mut c = Composition::new();
    c.set(Element::Carbon, 0.6);
    c.set(Element::Silicon, 0.4);
    let g = LatticeGraph {
        kind: LatticeKind::Cubic,
        composition: c,
        lattice_constant: 0.5,
        repetitions: (4, 4, 4),
        bond_order: 0.8,
    };

    // Warm-up: absorb any one-time lazy/once initialization outside the measured
    // window so it is not mistaken for hot-path allocation.
    ACTIVE.store(true, Ordering::SeqCst);
    for _ in 0..100 {
        let _ = epi.predict(&g);
    }
    ACTIVE.store(false, Ordering::SeqCst);
    COUNT.store(0, Ordering::SeqCst);

    // Measured window: many independent predictions.
    ACTIVE.store(true, Ordering::SeqCst);
    for _ in 0..50_000 {
        let _ = epi.predict(&g);
    }
    ACTIVE.store(false, Ordering::SeqCst);

    assert_eq!(
        COUNT.load(Ordering::SeqCst),
        0,
        "prediction hot path performed heap allocations"
    );
}
