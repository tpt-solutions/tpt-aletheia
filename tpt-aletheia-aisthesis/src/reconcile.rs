//! Telemetry reconciliation: epistemic error vectors, epsilon-threshold axiom
//! rewriting, and the experimental-delta record.

use crate::sensor::Sensor;
use tpt_aletheia_core::{EpistemicErrorVector, Hypothesis, PhysicalManifest, PropertyKey, Uuid};
use tpt_aletheia_episteme::{Episteme, EventStore, ExperimentalDelta};

/// Default epsilon threshold for triggering an axiom rewrite.
pub const DEFAULT_EPSILON: f64 = 0.01;

/// Properties whose corrections are learned by the substrate.
const LEARNED_KEYS: [PropertyKey; 6] = [
    PropertyKey::ThermalConductivity,
    PropertyKey::Density,
    PropertyKey::TensileStrength,
    PropertyKey::MeltingPoint,
    PropertyKey::ElectricalConductivity,
    PropertyKey::Mass,
];

/// Compute the epistemic error vector between the theoretical (substrate-predicted)
/// and measured (sensor) manifests for a fabricated hypothesis.
pub fn error_vector(
    hypothesis: &Hypothesis,
    theoretical: &PhysicalManifest,
    measured: &PhysicalManifest,
) -> EpistemicErrorVector {
    EpistemicErrorVector {
        hypothesis_id: hypothesis.id,
        theoretical_manifest: *theoretical,
        measured_manifest: *measured,
        delta: theoretical.relative_delta(measured),
    }
}

/// High-frequency polling of a sensor. (In simulation a single measurement
/// suffices; the loop models repeated sampling.)
pub fn poll<S: Sensor>(sensor: &mut S, hypothesis: &Hypothesis) -> PhysicalManifest {
    sensor.measure(hypothesis)
}

/// Reconcile a measurement against theory: optionally rewrite the substrate's
/// correction axioms when the error exceeds `epsilon`, and record the experiment.
///
/// This is the `ProvablePhysicalLaw::update_axiom` step of the loop: the observed
/// epistemic error vector folds back into `episteme`'s correction factors, so
/// subsequent predictions converge to empirical reality.
pub fn reconcile<S: EventStore>(
    epi: &mut Episteme<S>,
    hypothesis: &Hypothesis,
    measured: &PhysicalManifest,
    epsilon: f64,
) -> EpistemicErrorVector {
    let theoretical = epi.predict(&hypothesis.topology);
    let ev = error_vector(hypothesis, &theoretical, measured);

    if ev.delta > epsilon {
        // Fold the error back into the per-element correction factors. Because
        // both base and measured predictions are linear in element intrinsics,
        // the per-key ratio measured/base equals the hidden ground-truth factor,
        // so corrections converge to reality.
        let base = hypothesis.topology.predict_manifest();
        for (e, _) in hypothesis.topology.composition.iter() {
            for k in LEARNED_KEYS {
                if let (Some(b), Some(m)) = (base.get(k), measured.get(k)) {
                    if b != 0.0 {
                        let _ = epi.set_correction(e, k, m / b);
                    }
                }
            }
        }
    }

    let _ = epi.record_experiment(ExperimentalDelta {
        id: Uuid::new(),
        hypothesis_id: hypothesis.id,
        expected: theoretical,
        measured: *measured,
        delta: ev.delta,
    });
    ev
}
