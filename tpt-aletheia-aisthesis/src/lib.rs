//! `tpt-aletheia-aisthesis` — telemetry ingestion and epistemic reconciliation.
//!
//! Sensors measure the fabricated structure; the reconciler computes the
//! epistemic error vector and rewrites `episteme`'s correction axioms when the
//! error exceeds an epsilon threshold, teaching the system a new law of physics.

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod reconcile;
pub mod sensor;

pub use reconcile::{error_vector, poll, reconcile, DEFAULT_EPSILON};
#[cfg(feature = "std")]
pub use sensor::FileAdc;
pub use sensor::{
    AdcSensor, AdcSource, Calibration, ConstantAdc, Sensor, SensorError, SensorKind,
    SimulatedSensor,
};

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use tpt_aletheia_core::{
        Composition, Element, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest, ProofHash,
        PropertyKey, Uuid,
    };
    use tpt_aletheia_episteme::in_memory;

    fn carbon_hypothesis() -> Hypothesis {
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

    #[test]
    fn sensor_measures_scaled_reality() {
        let h = carbon_hypothesis();
        let base = h.topology.predict_manifest();
        let measured = SimulatedSensor::new().measure(&h);
        let tc_base = base.get(PropertyKey::ThermalConductivity).unwrap();
        let tc_meas = measured.get(PropertyKey::ThermalConductivity).unwrap();
        // Hidden ground truth for thermal conductivity is 0.96.
        assert!((tc_meas / tc_base - 0.96).abs() < 1e-9);
    }

    #[test]
    fn reconcile_converges_to_reality() {
        let mut epi = in_memory().unwrap();
        let h = carbon_hypothesis();
        let mut sensor = SimulatedSensor::new();

        let measured1 = sensor.measure(&h);
        let ev1 = reconcile(&mut epi, &h, &measured1, DEFAULT_EPSILON);
        assert!(
            ev1.delta > DEFAULT_EPSILON,
            "first error should exceed epsilon"
        );

        // After one correction, the substrate's prediction matches reality.
        let measured2 = sensor.measure(&h);
        let ev2 = reconcile(&mut epi, &h, &measured2, DEFAULT_EPSILON);
        assert!(
            ev2.delta < 1e-9,
            "second error should be ~0 after correction"
        );

        // The experiment was recorded in the substrate.
        assert_eq!(epi.graph().experiments.len(), 2);
    }

    #[test]
    fn adc_sensor_reads_calibrated_channels() {
        let mut sensor = AdcSensor::new(ConstantAdc(2.0));
        let h = carbon_hypothesis();
        let m = sensor.measure(&h);
        assert_eq!(m.get(PropertyKey::ThermalConductivity), Some(2.0));
        assert_eq!(m.get(PropertyKey::Mass), Some(2.0));
        assert_eq!(m.get(PropertyKey::TensileStrength), Some(2.0));
    }

    #[test]
    fn calibration_loads_and_applies_factors() {
        let dir = std::env::temp_dir();
        let path = dir.join("aletheia_calib.txt");
        let p = path.to_string_lossy().to_string();
        std::fs::write(
            &p,
            "# calibration\nthermal_conductivity 0.90\nmass 1.05 0.001\n",
        )
        .unwrap();
        let cal = Calibration::load(&p).expect("calibration loads");
        let mut base = PhysicalManifest::new();
        base.insert(PropertyKey::ThermalConductivity, 100.0);
        base.insert(PropertyKey::Mass, 1.0);
        let measured = cal.apply(&base);
        assert!((measured.get(PropertyKey::ThermalConductivity).unwrap() - 90.0).abs() < 1e-9);
        assert!((measured.get(PropertyKey::Mass).unwrap() - 1.051).abs() < 1e-9);
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn file_adc_loads_recorded_channels() {
        let dir = std::env::temp_dir();
        let path = dir.join("aletheia_adc.csv");
        let p = path.to_string_lossy().to_string();
        std::fs::write(&p, "0, 0.91\n1 1.02\n# comment\n").unwrap();
        let mut adc = FileAdc::load(&p).expect("adc loads");
        assert!((adc.read(0).unwrap() - 0.91).abs() < 1e-12);
        assert!((adc.read(1).unwrap() - 1.02).abs() < 1e-12);
        assert!(adc.read(2).is_err());
        let _ = std::fs::remove_file(&p);
    }
}
