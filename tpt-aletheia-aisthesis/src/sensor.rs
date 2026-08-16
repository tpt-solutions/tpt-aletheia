//! Sensor ingestion interfaces and the simulated sensor backend.

#[cfg(feature = "std")]
use std::collections::HashMap;
use tpt_aletheia_core::{Hypothesis, PhysicalManifest, PropertyKey};

use alloc::boxed::Box;
#[cfg(feature = "std")]
use alloc::vec::Vec;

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

/// Sensor calibration: per-property multiplicative (`factor`) and additive
/// (`offset`) corrections mapping the *nominal* model prediction onto the real
/// physical response measured by hardware.
///
/// Unlike the hardcoded development `ground_truth()`, a [`Calibration`] is loaded
/// from a calibration file (see [`Calibration::load`]) so that sim-to-real
/// transfer uses real instrument factors rather than invented ones.
#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    /// Multiplicative scale applied to each modelled property.
    factors: PhysicalManifest,
    /// Additive offset (in property units) applied after scaling.
    offsets: PhysicalManifest,
}

impl Calibration {
    /// The identity calibration (no correction): `measured == predicted`.
    pub fn identity() -> Self {
        let mut factors = PhysicalManifest::new();
        for k in PropertyKey::all() {
            factors.insert(k, 1.0);
        }
        let mut offsets = PhysicalManifest::new();
        for k in PropertyKey::all() {
            offsets.insert(k, 0.0);
        }
        Calibration { factors, offsets }
    }

    /// Wrap an explicit factor set (zero offsets).
    pub fn from_manifest(factors: PhysicalManifest) -> Self {
        let mut offsets = PhysicalManifest::new();
        for k in PropertyKey::all() {
            offsets.insert(k, 0.0);
        }
        Calibration { factors, offsets }
    }

    /// The development ground-truth factors the loop was originally tuned against
    /// (carbon-silicate thermal resistance ~4% low, etc., design doc §3). Used as
    /// the default so existing behaviour is preserved.
    pub fn default_truth() -> Self {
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
        Calibration::from_manifest(m)
    }

    /// Load a calibration file. Each non-empty, non-comment (`#`) line is either
    /// `property_label factor` or `property_label factor offset`. Unknown labels
    /// are skipped. This is the sim-to-real entry point: supply real instrument
    /// calibration factors here instead of the hardcoded development defaults.
    /// (`std` only — reads from the OS filesystem.)
    #[cfg(feature = "std")]
    pub fn load(path: &str) -> Result<Self, SensorError> {
        let text = std::fs::read_to_string(path)
            .map_err(|_| SensorError("calibration file unreadable"))?;
        let mut cal = Calibration::identity();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let key = PropertyKey::from_label(parts[0])
                .ok_or(SensorError("unknown property in calibration"))?;
            let factor: f64 = parts[1]
                .parse()
                .map_err(|_| SensorError("invalid factor in calibration"))?;
            let offset: f64 = if parts.len() >= 3 {
                parts[2]
                    .parse()
                    .map_err(|_| SensorError("invalid offset in calibration"))?
            } else {
                0.0
            };
            cal.factors.insert(key, factor);
            cal.offsets.insert(key, offset);
        }
        Ok(cal)
    }

    /// Apply this calibration to a nominal predicted manifest.
    pub fn apply(&self, base: &PhysicalManifest) -> PhysicalManifest {
        let mut out = *base;
        for (k, _) in base.iter() {
            let factor = self.factors.get(k).unwrap_or(1.0);
            let offset = self.offsets.get(k).unwrap_or(0.0);
            if let Some(v) = base.get(k) {
                out.insert(k, v * factor + offset);
            }
        }
        out
    }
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

    /// Build a simulated sensor from a loaded [`Calibration`] (sim-to-real).
    pub fn with_calibration(cal: Calibration) -> Self {
        SimulatedSensor {
            truth: cal.factors,
        }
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

/// A source of raw analog readings for a multichannel ADC. Real hardware (SPI/I2C
/// ADC, op-amp front-end) implements this; `ConstantAdc` is a stand-in for tests.
pub trait AdcSource {
    /// Read one raw sample (in device units) from `channel`.
    fn read(&mut self, channel: u8) -> Result<f64, SensorError>;
}

/// Error surfaced by an [`AdcSource`] (e.g. hardware timeout, out-of-range).
#[derive(Clone, Copy, Debug)]
pub struct SensorError(pub &'static str);

impl core::fmt::Display for SensorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "sensor error: {}", self.0)
    }
}

#[cfg(feature = "std")]
impl std::error::Error for SensorError {}

/// Stand-in ADC returning a constant value on every channel (tests / simulation).
pub struct ConstantAdc(pub f64);

impl AdcSource for ConstantAdc {
    fn read(&mut self, _channel: u8) -> Result<f64, SensorError> {
        Ok(self.0)
    }
}

/// A real-ADC stand-in that replays raw channel samples captured from hardware
/// (or a calibration rig) stored in a file. Each non-empty, non-comment (`#`)
/// line is `channel,raw_value` (comma- or whitespace-separated). This is the
/// sim-to-real / hardware bridge: point it at a recording from the real
/// multichannel ADC instead of the synthetic [`ConstantAdc`]. (`std` only.)
#[cfg(feature = "std")]
pub struct FileAdc {
    channels: HashMap<u8, f64>,
}

#[cfg(feature = "std")]
impl FileAdc {
    /// Load channel→raw-value mappings from `path`.
    pub fn load(path: &str) -> Result<Self, SensorError> {
        let text = std::fs::read_to_string(path)
            .map_err(|_| SensorError("adc recording file unreadable"))?;
        let mut channels = HashMap::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let parts: Vec<&str> = line.split([',', ' ']).filter(|s| !s.is_empty()).collect();
            if parts.len() < 2 {
                continue;
            }
            let ch: u8 = parts[0]
                .parse()
                .map_err(|_| SensorError("invalid adc channel"))?;
            let val: f64 = parts[1]
                .parse()
                .map_err(|_| SensorError("invalid adc value"))?;
            channels.insert(ch, val);
        }
        Ok(FileAdc { channels })
    }
}

#[cfg(feature = "std")]
impl AdcSource for FileAdc {
    fn read(&mut self, channel: u8) -> Result<f64, SensorError> {
        self.channels
            .get(&channel)
            .copied()
            .ok_or(SensorError("adc channel not present in recording"))
    }
}

/// Default channel → property calibration `(channel, property, scale, offset)`.
/// A real deployment would replace this with a per-device calibration table.
const ADC_CALIBRATION: [(u8, PropertyKey, f64, f64); 3] = [
    (0, PropertyKey::ThermalConductivity, 1.0, 0.0),
    (1, PropertyKey::Mass, 1.0, 0.0),
    (2, PropertyKey::TensileStrength, 1.0, 0.0),
];

/// A sensor backed by a real [`AdcSource`]. Each calibrated channel is read and
/// mapped (`raw × scale + offset`) into the corresponding physical property,
/// replacing the simulated ground-truth model used during development.
pub struct AdcSensor {
    source: Box<dyn AdcSource>,
}

impl AdcSensor {
    pub fn new<S: AdcSource + 'static>(source: S) -> Self {
        AdcSensor {
            source: Box::new(source),
        }
    }

    /// Build an ADC-backed sensor from a recorded channel file (see [`FileAdc`]).
    #[cfg(feature = "std")]
    pub fn from_file(path: &str) -> Result<Self, SensorError> {
        Ok(AdcSensor::new(FileAdc::load(path)?))
    }
}

impl Sensor for AdcSensor {
    fn measure(&mut self, _hypothesis: &Hypothesis) -> PhysicalManifest {
        let mut m = PhysicalManifest::new();
        for (ch, key, scale, offset) in ADC_CALIBRATION.iter() {
            if let Ok(raw) = self.source.read(*ch) {
                m.insert(*key, raw * scale + offset);
            }
        }
        m
    }
}
