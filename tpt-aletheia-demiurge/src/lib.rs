//! `tpt-aletheia-demiurge` — the fabrication compiler bridging verified mathematics
//! to physical matter via a pluggable Hardware Abstraction Layer (HAL).

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod compiler;
pub mod hal;

pub use compiler::{element_material, Compiler};
pub use hal::{
    encode_directive, encode_with, BufferTransport, ExecutionReport, FrameCodec, Hal, HalError,
    HalState, NoopTransport, RealHal, SimulatedHal, Transport,
};
#[cfg(feature = "std")]
pub use hal::{FileTransport, StdoutTransport};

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

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use std::string::String;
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
    fn frame_codecs_emit_distinct_device_frames() {
        use tpt_aletheia_core::FabricationDirective;
        let d = FabricationDirective::MoveKinematicAxis {
            axis: tpt_aletheia_core::Axis::X,
            position_mm: 1.0,
            velocity: 2.0,
        };
        let debug = encode_with(FrameCodec::Debug, &d);
        let gcode = encode_with(FrameCodec::Gcode, &d);
        let robot = encode_with(FrameCodec::Robot, &d);
        let fluidic = encode_with(FrameCodec::Fluidic, &d);
        assert_eq!(debug, b"MOV X 1.000 2.000\n".to_vec());
        assert_eq!(gcode, b"G1 X1.000 F120\n".to_vec());
        assert!(String::from_utf8_lossy(&robot).contains("\"op\":\"move\""));
        assert_eq!(fluidic, b"STAGE X 1.000\n".to_vec());
    }

    #[test]
    fn file_transport_writes_frames() {
        let path = std::env::temp_dir().join("aletheia_test_part.nc");
        let p = path.to_string_lossy().to_string();
        {
            let mut hal =
                RealHal::with_codec(FileTransport::create(&p).unwrap(), FrameCodec::Gcode);
            let report = fabricate(&mut hal, &sample_hypothesis()).unwrap();
            assert!(report.directives_executed > 0);
        }
        let written = std::fs::read(&p).unwrap();
        assert!(String::from_utf8_lossy(&written).contains("G1"));
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn total_extruded_volume_is_not_double_counted() {
        // Mass conservation: the kinematic scaffold and the chemical phase together
        // must deposit exactly `mass * 1e6` µL, never twice that (see TODO §9).
        let h = sample_hypothesis();
        let mass = h
            .expected_properties
            .get(PropertyKey::Mass)
            .unwrap_or(1e-3)
            .max(1e-6);
        let dirs = Compiler::new().compile(&h);
        let total: f64 = dirs
            .iter()
            .filter_map(|d| match d {
                FabricationDirective::ExtrudeMaterial { volume_ul, .. } => Some(*volume_ul),
                _ => None,
            })
            .sum();
        assert!(
            (total - mass * 1e6).abs() < 1e-6,
            "expected {:.3} µL of extrusion, got {:.3}",
            mass * 1e6,
            total
        );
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
