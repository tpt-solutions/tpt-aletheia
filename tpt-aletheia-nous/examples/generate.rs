//! Example: generate candidate hypotheses for a target property.
//!
//! `nous` scans the substrate for epistemic gaps and generates candidate
//! lattices. Here we seed a single improvement target (higher thermal
//! conductivity) and ask the engine for ranked candidates. Run with:
//! `cargo run -p tpt-aletheia-nous --example generate`

use tpt_aletheia_core::Uuid;
use tpt_aletheia_episteme::{in_memory, AxiomCategory, PhysicalAxiom};
use tpt_aletheia_nous::Nous;

fn main() {
    let mut epi = in_memory().expect("substrate");
    epi.add_axiom(PhysicalAxiom::new(
        Uuid::new(),
        "target:thermal_conductivity",
        350.0,
        "W/m/K",
        AxiomCategory::MaterialProperty,
    ))
    .expect("seed axiom");

    let mut nous = Nous::new(0xC0FFEE);
    let candidates = nous.generate(&epi, 5, None);

    println!("Top {} candidate topologies:", candidates.len());
    for (i, c) in candidates.iter().enumerate() {
        let tc = c
            .expected_properties
            .get(tpt_aletheia_core::PropertyKey::ThermalConductivity)
            .unwrap_or(0.0);
        println!(
            "  #{:<2} {:?} reps={:?} bond={:.2} predicted_k={:.1} W/m/K",
            i + 1,
            c.topology.kind,
            c.topology.repetitions,
            c.topology.bond_order,
            tc
        );
    }
}
