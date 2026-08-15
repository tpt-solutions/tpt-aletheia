//! Example: implement a custom sensor and reconcile one experiment.
//!
//! `aisthesis` measures fabricated structures through any type implementing the
//! `Sensor` trait. Replace `SimulatedSensor` with a real ADC/telemetry backend by
//! implementing `measure`. Run with:
//! `cargo run -p tpt-aletheia-aisthesis --example custom_sensor`

use tpt_aletheia_aisthesis::{reconcile, Sensor, DEFAULT_EPSILON};
use tpt_aletheia_core::{
    Composition, Element, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest, ProofHash,
    PropertyKey, Uuid,
};
use tpt_aletheia_episteme::in_memory;

/// A sensor that systematically underestimates thermal conductivity by 5%.
struct BiasedSensor;

impl Sensor for BiasedSensor {
    fn measure(&mut self, h: &Hypothesis) -> PhysicalManifest {
        let base = h.topology.predict_manifest();
        let mut measured = base;
        if let Some(v) = base.get(PropertyKey::ThermalConductivity) {
            measured.insert(PropertyKey::ThermalConductivity, v * 0.95);
        }
        measured
    }
}

fn sample_hypothesis() -> Hypothesis {
    let mut c = Composition::new();
    c.set(Element::Carbon, 1.0);
    let g = LatticeGraph {
        kind: LatticeKind::Cubic,
        composition: c,
        lattice_constant: 0.5,
        repetitions: (4, 4, 4),
        bond_order: 0.8,
    };
    Hypothesis {
        id: Uuid::new(),
        topology: g,
        expected_properties: PhysicalManifest::new(),
        proof_dependency: ProofHash::ZERO,
    }
}

fn main() {
    let mut epi = in_memory().expect("substrate");
    let h = sample_hypothesis();
    let mut sensor = BiasedSensor;

    // First measurement exceeds epsilon -> an axiom rewrite is triggered.
    let ev1 = reconcile(&mut epi, &h, &sensor.measure(&h), DEFAULT_EPSILON);
    println!(
        "delta after 1st measurement: {:.4} (epsilon = {})",
        ev1.delta, DEFAULT_EPSILON
    );

    // After the correction is learned, the prediction tracks the biased sensor.
    let ev2 = reconcile(&mut epi, &h, &sensor.measure(&h), DEFAULT_EPSILON);
    println!("delta after 2nd measurement: {:.6}", ev2.delta);
}
