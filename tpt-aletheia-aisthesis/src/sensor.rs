//! Sensor ingestion interfaces and the simulated sensor backend.

use tpt_aletheia_core::{Hypothesis, PhysicalManifest, PropertyKey};

/// Kinds of physical sensors polled by `aisthesis`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SensorKind {
    Thermocouple,
    StrainGauge,
    Optical,
    Multimeter,
}

/// A telemetry source that measures the physical manifestation of a fabricated
/// structure.
pub trait Sensor {
    /// Poll and return the measured physical manifest for a fabricated hypothesis.
    fn measure(&mut self, hypothesis: &Hypothesis) -> PhysicalManifest;
}

/// Hidden ground-truth multiplicative factors representing the real physics that
/// the model initially gets wrong (e.g. carbon-silicate thermal resistance is
/// 4% lower than first predicted — see design doc §3).
fn ground_truth() -> PhysicalManifest {
    let mut m = PhysicalManifest::new();
    m.insert(PropertyKey::ThermalConductivity, 0.96);
    m.insert(PropertyKey::Density, 1.0);
    m.insert(PropertyKey::TensileStrength, 0.98);
    m.insert(PropertyKey::MeltingPoint, 1.0);
    m.insert(PropertyKey::ElectricalConductivity, 0.95);
    m.insert(PropertyKey::Mass, 1.02);
    m.insert(PropertyKey::Hardness, 0.99);
    m.insert(PropertyKey::SpecificHeat, 1.0);
    m.insert(PropertyKey::ThermalExpansion, 1.01);
    m.insert(PropertyKey::SynthesisCost, 1.0);
    m
}

/// A simulated sensor: derives a "measured" manifest from the *uncorrected*
/// theoretical prediction scaled by the hidden ground-truth factors. This lets
/// the loop demonstrably converge as `episteme` corrections are learned.
pub struct SimulatedSensor {
    truth: PhysicalManifest,
}

impl SimulatedSensor {
    pub fn new() -> Self {
        SimulatedSensor {
            truth: ground_truth(),
        }
    }

    /// Override the hidden ground truth (for tests).
    pub fn with_truth(truth: PhysicalManifest) -> Self {
        SimulatedSensor { truth }
    }
}

impl Default for SimulatedSensor {
    fn default() -> Self {
        Self::new()
    }
}

impl Sensor for SimulatedSensor {
    fn measure(&mut self, hypothesis: &Hypothesis) -> PhysicalManifest {
        let base = hypothesis.topology.predict_manifest();
        let mut measured = base;
        for (k, factor) in self.truth.iter() {
            if let Some(v) = base.get(k) {
                measured.insert(k, v * factor);
            }
        }
        measured
    }
}
