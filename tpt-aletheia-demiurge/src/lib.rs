//! `tpt-aletheia-demiurge` — the fabrication compiler bridging verified mathematics
//! to physical matter via a pluggable Hardware Abstraction Layer (HAL).

pub mod compiler;
pub mod hal;

pub use compiler::{element_material, Compiler};
pub use hal::{
    encode_directive, BufferTransport, ExecutionReport, Hal, HalError, HalState, NoopTransport,
    RealHal, SimulatedHal, Transport,
};

/// Compile a verified hypothesis and execute the resulting directive stream on a
/// HAL backend, returning the execution report.
pub fn fabricate<H: Hal>(
    hal: &mut H,
    hypothesis: &tpt_aletheia_core::Hypothesis,
) -> Result<ExecutionReport, HalError> {
    let compiler = Compiler::new();
    let directives = compiler.compile(hypothesis);
    hal.execute(&directives)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tpt_aletheia_core::{
        Composition, Element, FabricationDirective, Hypothesis, LatticeGraph, LatticeKind,
        PhysicalManifest, ProofHash, PropertyKey, Uuid,
    };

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

    #[test]
    fn compile_terminates_with_halt() {
        let dirs = Compiler::new().compile(&sample_hypothesis());
        assert!(!dirs.is_empty());
        assert!(matches!(dirs.last(), Some(FabricationDirective::Halt(_))));
        assert!(dirs.len() > 8);
    }

    #[test]
    fn simulated_hal_executes_stream() {
        let mut hal = SimulatedHal::new();
        let report = fabricate(&mut hal, &sample_hypothesis()).unwrap();
        assert!(report.directives_executed > 0);
        assert!(report.total_extruded_ul > 0.0);
    }

    #[test]
    fn real_hal_transmits_frames() {
        let mut hal = RealHal::new(BufferTransport::new());
        let report = fabricate(&mut hal, &sample_hypothesis()).unwrap();
        assert!(report.directives_executed > 0);
        assert!(report.total_extruded_ul > 0.0);
    }

    #[test]
    fn encode_directive_emits_frames() {
        use tpt_aletheia_core::FabricationDirective;
        let frames = encode_directive(&FabricationDirective::Halt(
            tpt_aletheia_core::String16::from_str("done"),
        ));
        assert_eq!(frames, b"HLT done\n".to_vec());
        let mov = encode_directive(&FabricationDirective::MoveKinematicAxis {
            axis: tpt_aletheia_core::Axis::X,
            position_mm: 1.0,
            velocity: 2.0,
        });
        assert_eq!(mov, b"MOV X 1.000 2.000\n".to_vec());
    }
}
