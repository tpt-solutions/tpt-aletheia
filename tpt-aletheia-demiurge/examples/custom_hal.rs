//! Example: implement a custom Hardware Abstraction Layer.
//!
//! `demiurge` compiles verified hypotheses into a `FabricationDirective` stream
//! and executes it against any type implementing the `Hal` trait. Swap the
//! `SimulatedHal` for your own CNC / robotic / fluidic backend by implementing
//! `execute`. Run with:
//! `cargo run -p tpt-aletheia-demiurge --example custom_hal`

use tpt_aletheia_core::{
    Composition, Element, FabricationDirective, Hypothesis, LatticeGraph, LatticeKind,
    PhysicalManifest, ProofHash, PropertyKey, Uuid,
};
use tpt_aletheia_demiurge::{fabricate, Compiler, ExecutionReport, Hal, HalError};

/// A trivial HAL that merely counts and validates directives (no real hardware).
struct CountingHal {
    directives_executed: usize,
    total_extruded_ul: f64,
}

impl Hal for CountingHal {
    fn execute(
        &mut self,
        directives: &[FabricationDirective],
    ) -> Result<ExecutionReport, HalError> {
        for d in directives {
            match d {
                FabricationDirective::ExtrudeMaterial { volume_ul, .. } => {
                    self.total_extruded_ul += volume_ul;
                }
                FabricationDirective::Halt(_) => break,
                _ => {}
            }
        }
        let executed = directives
            .iter()
            .take_while(|d| !matches!(d, FabricationDirective::Halt(_)))
            .count();
        self.directives_executed += executed;
        Ok(ExecutionReport {
            directives_executed: executed,
            peak_temperature_c: 0.0,
            total_extruded_ul: self.total_extruded_ul,
            final_position: [0.0; 3],
        })
    }
}

fn sample_hypothesis() -> Hypothesis {
    let mut c = Composition::new();
    c.set(Element::Carbon, 0.7);
    c.set(Element::Silicon, 0.3);
    let g = LatticeGraph {
        kind: LatticeKind::Hexagonal,
        composition: c,
        lattice_constant: 0.5,
        repetitions: (3, 3, 3),
        bond_order: 0.8,
    };
    let mut m = PhysicalManifest::new();
    m.insert(PropertyKey::Mass, 1e-3);
    m.insert(PropertyKey::MeltingPoint, 1500.0);
    Hypothesis {
        id: Uuid::new(),
        topology: g,
        expected_properties: m,
        proof_dependency: ProofHash::ZERO,
    }
}

fn main() {
    let _ = Compiler::new();
    let mut hal = CountingHal {
        directives_executed: 0,
        total_extruded_ul: 0.0,
    };
    let report = fabricate(&mut hal, &sample_hypothesis()).expect("fabricate");
    println!(
        "custom HAL executed {} directives, extruded {:.3} µL",
        report.directives_executed, report.total_extruded_ul
    );
}
