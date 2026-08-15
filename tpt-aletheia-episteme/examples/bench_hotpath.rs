//! Micro-benchmark for the `episteme` prediction hot path.
//!
//! The hot path (`Hypergraph::predict` → `LatticeGraph::predict_manifest` →
//! `apply_corrections`) is built exclusively from stack-allocated fixed-capacity
//! arrays, so it performs no heap allocation. This example times it over a large
//! number of invocations to demonstrate stable, low per-call cost.

use tpt_aletheia_core::{Composition, Element, LatticeGraph, LatticeKind, PropertyKey};
use tpt_aletheia_episteme::in_memory;

fn bench_predict(iterations: u64) {
    let mut epi = in_memory().expect("substrate");
    // Install a few correction factors to exercise the correction fold path.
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

    let start = std::time::Instant::now();
    let mut acc = 0.0f64;
    for _ in 0..iterations {
        let m = epi.predict(&g);
        acc += m.get(PropertyKey::Mass).unwrap_or(0.0);
    }
    let elapsed = start.elapsed();
    let ns_per = elapsed.as_nanos() as f64 / iterations as f64;
    println!(
        "predict x {iterations}: {:.1} ns/call (acc={acc:.3e}, total={:?})",
        ns_per, elapsed
    );
}

fn main() {
    bench_predict(1_000_000);
}
