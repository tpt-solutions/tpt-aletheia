//! Standalone `cargo bench` target for the `episteme` prediction hot path.
//!
//! Unlike the `bench_hotpath` example, this is a `[[bench]]` target with
//! `harness = false`, so `cargo bench` drives it directly. The hot path
//! (`Hypergraph::predict` → `LatticeGraph::predict_manifest` → correction fold)
//! is built entirely from stack-allocated fixed-capacity arrays and performs no
//! heap allocation; this bench times it and is paired with the `alloc_guard`
//! integration test which asserts the allocation-free invariant.

use std::time::Instant;

use tpt_aletheia_core::{Composition, Element, LatticeGraph, LatticeKind, PropertyKey};
use tpt_aletheia_episteme::in_memory;

fn main() {
    let iterations: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000_000);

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

    // Warm-up: ensure any one-time setup outside the measured region settles.
    for _ in 0..1000 {
        let _ = epi.predict(&g);
    }

    let start = Instant::now();
    let mut acc = 0.0f64;
    for _ in 0..iterations {
        let m = epi.predict(&g);
        acc += m.get(PropertyKey::Mass).unwrap_or(0.0);
    }
    let elapsed = start.elapsed();
    let ns_per = elapsed.as_nanos() as f64 / iterations as f64;

    println!(
        "predict x {iterations}: {ns_per:.1} ns/call (acc={acc:.3e}, total={elapsed:?})"
    );
}
