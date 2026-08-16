//! Physical properties and fixed-capacity property bags.

use crate::id::Uuid;

/// A measurable physical property, tagged with its canonical units.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum PropertyKey {
    /// Thermal conductivity (W·m⁻¹·K⁻¹).
    ThermalConductivity = 0,
    /// Mass (kg).
    Mass = 1,
    /// Tensile strength (Pa).
    TensileStrength = 2,
    /// Melting point (K).
    MeltingPoint = 3,
    /// Electrical conductivity (S·m⁻¹).
    ElectricalConductivity = 4,
    /// Density (kg·m⁻³).
    Density = 5,
    /// Vickers hardness (Pa).
    Hardness = 6,
    /// Specific heat capacity (J·kg⁻¹·K⁻¹).
    SpecificHeat = 7,
    /// Coefficient of thermal expansion (K⁻¹).
    ThermalExpansion = 8,
    /// Relative cost of synthesis (dimensionless, normalized 0..1).
    SynthesisCost = 9,
    /// Available energy budget for synthesis (J).
    EnergyBudget = 10,
    /// Maximum force the part must withstand (N).
    MaxApplicableForce = 11,
    /// Ambient operating temperature (K).
    AmbientTemperature = 12,
}

impl PropertyKey {
    /// Total number of distinct property keys.
    pub const COUNT: usize = 13;

    /// All distinct property keys.
    pub const fn all() -> [PropertyKey; Self::COUNT] {
        [
            Self::ThermalConductivity,
            Self::Mass,
            Self::TensileStrength,
            Self::MeltingPoint,
            Self::ElectricalConductivity,
            Self::Density,
            Self::Hardness,
            Self::SpecificHeat,
            Self::ThermalExpansion,
            Self::SynthesisCost,
            Self::EnergyBudget,
            Self::MaxApplicableForce,
            Self::AmbientTemperature,
        ]
    }

    /// Discriminant used for persistence.
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Recover a key from its discriminant.
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::ThermalConductivity),
            1 => Some(Self::Mass),
            2 => Some(Self::TensileStrength),
            3 => Some(Self::MeltingPoint),
            4 => Some(Self::ElectricalConductivity),
            5 => Some(Self::Density),
            6 => Some(Self::Hardness),
            7 => Some(Self::SpecificHeat),
            8 => Some(Self::ThermalExpansion),
            9 => Some(Self::SynthesisCost),
            10 => Some(Self::EnergyBudget),
            11 => Some(Self::MaxApplicableForce),
            12 => Some(Self::AmbientTemperature),
            _ => None,
        }
    }

    /// Human-readable label used in logs and telemetry.
    pub const fn label(self) -> &'static str {
        match self {
            Self::ThermalConductivity => "thermal_conductivity",
            Self::Mass => "mass",
            Self::TensileStrength => "tensile_strength",
            Self::MeltingPoint => "melting_point",
            Self::ElectricalConductivity => "electrical_conductivity",
            Self::Density => "density",
            Self::Hardness => "hardness",
            Self::SpecificHeat => "specific_heat",
            Self::ThermalExpansion => "thermal_expansion",
            Self::SynthesisCost => "synthesis_cost",
            Self::EnergyBudget => "energy_budget",
            Self::MaxApplicableForce => "max_applicable_force",
            Self::AmbientTemperature => "ambient_temperature",
        }
    }

    /// Recover a key from its [`label`](Self::label). Inverse of `label`; returns
    /// `None` for an unknown label.
    pub fn from_label(s: &str) -> Option<Self> {
        let s = s.trim();
        Self::all().into_iter().find(|k| k.label() == s)
    }
}

/// A fixed-capacity map from [`PropertyKey`] to scalar value.
///
/// Backed by a stack array; no heap allocation. When full and the key is absent,
/// the least-recently inserted slot is overwritten and rotated to the most-recent
/// position (acceptable for the bounded property sets used by the loop).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PropertyBag<const N: usize> {
    keys: [Option<PropertyKey>; N],
    vals: [f64; N],
    len: usize,
}

impl<const N: usize> PropertyBag<N> {
    /// Create an empty bag.
    pub const fn new() -> Self {
        const NONE: Option<PropertyKey> = None;
        PropertyBag {
            keys: [NONE; N],
            vals: [0.0; N],
            len: 0,
        }
    }

    /// Number of stored properties.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Whether the bag is empty.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Capacity of the bag.
    pub const fn capacity(&self) -> usize {
        N
    }

    fn index_of(&self, key: PropertyKey) -> Option<usize> {
        self.keys[..self.len].iter().position(|k| *k == Some(key))
    }

    /// Insert or overwrite a property. When full and the key is absent, the
    /// least-recently inserted slot is overwritten and rotated to the most-recent
    /// position. Always returns `true`.
    pub fn insert(&mut self, key: PropertyKey, value: f64) -> bool {
        if let Some(i) = self.index_of(key) {
            self.vals[i] = value;
            return true;
        }
        if self.len >= N {
            // Overwrite the least-recently inserted slot (index 0) and rotate it
            // to the end so it becomes the most-recent entry.
            self.keys.copy_within(1..N, 0);
            self.vals.copy_within(1..N, 0);
            self.keys[N - 1] = Some(key);
            self.vals[N - 1] = value;
            return true;
        }
        self.keys[self.len] = Some(key);
        self.vals[self.len] = value;
        self.len += 1;
        true
    }

    /// Read a property, if present.
    pub fn get(&self, key: PropertyKey) -> Option<f64> {
        self.index_of(key).map(|i| self.vals[i])
    }

    /// Iterate over the stored (key, value) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (PropertyKey, f64)> + '_ {
        (0..self.len).filter_map(move |i| self.keys[i].map(|k| (k, self.vals[i])))
    }

    /// Weighted relative L2 distance between two bags, over the intersection of
    /// their keys, normalized so a result of `1.0` ≈ a 100% relative error.
    pub fn relative_delta(&self, other: &Self) -> f64 {
        let mut acc = 0.0;
        let mut count = 0usize;
        for (k, a) in self.iter() {
            if let Some(b) = other.get(k) {
                let scale = a.abs().max(b.abs()).max(1e-9);
                let d = (a - b) / scale;
                acc += d * d;
                count += 1;
            }
        }
        if count == 0 {
            0.0
        } else {
            (acc / count as f64).sqrt()
        }
    }
}

impl<const N: usize> Default for PropertyBag<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// The predicted or measured physical manifestation of a structure.
pub type PhysicalManifest = PropertyBag<10>;

/// Environmental / operational boundary conditions under which a law is verified.
pub type BoundaryConditions = PropertyBag<6>;

/// Helper to build a [`PhysicalManifest`] declaratively in tests and seeding.
pub fn manifest(pairs: &[(PropertyKey, f64)]) -> PhysicalManifest {
    let mut m = PhysicalManifest::new();
    for &(k, v) in pairs {
        m.insert(k, v);
    }
    m
}

/// A marker tying a hypothesis to a particular predicted parent structure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Provenance(pub Uuid);
