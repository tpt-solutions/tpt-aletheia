//! `tpt-aletheia-aisthesis` — telemetry ingestion and epistemic reconciliation.
//!
//! Sensors measure the fabricated structure; the reconciler computes the
//! epistemic error vector and rewrites `episteme`'s correction axioms when the
//! error exceeds an epsilon threshold, teaching the system a new law of physics.

pub mod reconcile;
pub mod sensor;

pub use reconcile::{error_vector, poll, reconcile, DEFAULT_EPSILON};
pub use sensor::{
    AdcSensor, AdcSource, ConstantAdc, Sensor, SensorError, SensorKind, SimulatedSensor,
};

#[cfg(test)]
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
}
