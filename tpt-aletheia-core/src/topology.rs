//! Structural topology primitives: elements, compositions, and lattice graphs.

use crate::properties::{PhysicalManifest, PropertyKey};

/// A chemical element participating in a synthesized structure.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum Element {
    Carbon = 0,
    Silicon = 1,
    Oxygen = 2,
    Hydrogen = 3,
    Iron = 4,
    Aluminium = 5,
    Titanium = 6,
    Copper = 7,
    Nitrogen = 8,
    Boron = 9,
}

impl Element {
    pub const ALL: [Element; 10] = [
        Element::Carbon,
        Element::Silicon,
        Element::Oxygen,
        Element::Hydrogen,
        Element::Iron,
        Element::Aluminium,
        Element::Titanium,
        Element::Copper,
        Element::Nitrogen,
        Element::Boron,
    ];

    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Carbon),
            1 => Some(Self::Silicon),
            2 => Some(Self::Oxygen),
            3 => Some(Self::Hydrogen),
            4 => Some(Self::Iron),
            5 => Some(Self::Aluminium),
            6 => Some(Self::Titanium),
            7 => Some(Self::Copper),
            8 => Some(Self::Nitrogen),
            9 => Some(Self::Boron),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Carbon => "C",
            Self::Silicon => "Si",
            Self::Oxygen => "O",
            Self::Hydrogen => "H",
            Self::Iron => "Fe",
            Self::Aluminium => "Al",
            Self::Titanium => "Ti",
            Self::Copper => "Cu",
            Self::Nitrogen => "N",
            Self::Boron => "B",
        }
    }

    /// Intrinsic bulk properties of the pure element (representative values used
    /// as the baseline for rule-of-mixtures predictions).
    pub fn intrinsic(&self) -> PhysicalManifest {
        use PropertyKey::*;
        let mut m = PhysicalManifest::new();
        let (tc, rho, ts, mp, ec) = match self {
            Element::Carbon => (430.0, 2260.0, 1.0e10, 3800.0, 1.0e5),
            Element::Silicon => (149.0, 2330.0, 7.0e9, 1687.0, 4.3e2),
            Element::Oxygen => (0.026, 1.429, 0.0, 54.36, 0.0),
            Element::Hydrogen => (0.180, 0.0899, 0.0, 13.99, 0.0),
            Element::Iron => (80.4, 7874.0, 5.0e8, 1811.0, 1.0e7),
            Element::Aluminium => (237.0, 2700.0, 9.0e7, 933.0, 3.5e7),
            Element::Titanium => (21.9, 4506.0, 4.3e8, 1941.0, 2.4e6),
            Element::Copper => (401.0, 8960.0, 2.1e8, 1358.0, 5.96e7),
            Element::Nitrogen => (0.026, 1.251, 0.0, 63.15, 0.0),
            Element::Boron => (27.0, 2340.0, 1.0e9, 2349.0, 1.0e3),
        };
        m.insert(ThermalConductivity, tc);
        m.insert(Density, rho);
        m.insert(TensileStrength, ts);
        m.insert(MeltingPoint, mp);
        m.insert(ElectricalConductivity, ec);
        m
    }
}

/// A fixed-size chemical composition as element fractions (should sum to ~1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Composition {
    elems: [Option<Element>; 6],
    fracs: [f64; 6],
    len: usize,
}

impl Composition {
    pub const fn new() -> Self {
        Composition {
            elems: [None; 6],
            fracs: [0.0; 6],
            len: 0,
        }
    }

    pub fn set(&mut self, e: Element, frac: f64) -> bool {
        if let Some(i) = self.elems[..self.len].iter().position(|x| *x == Some(e)) {
            self.fracs[i] = frac;
            return true;
        }
        if self.len >= 6 {
            return false;
        }
        self.elems[self.len] = Some(e);
        self.fracs[self.len] = frac;
        self.len += 1;
        true
    }

    pub fn get(&self, e: Element) -> f64 {
        self.elems[..self.len]
            .iter()
            .position(|x| *x == Some(e))
            .map(|i| self.fracs[i])
            .unwrap_or(0.0)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Element, f64)> + '_ {
        (0..self.len).filter_map(move |i| self.elems[i].map(|e| (e, self.fracs[i])))
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn total(&self) -> f64 {
        let mut s = 0.0;
        for i in 0..self.len {
            s += self.fracs[i];
        }
        s
    }
}

impl Default for Composition {
    fn default() -> Self {
        Self::new()
    }
}

/// The crystallographic family of a lattice.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum LatticeKind {
    Cubic = 0,
    Hexagonal = 1,
    Tetragonal = 2,
    Orthorhombic = 3,
    Amorphous = 4,
}

impl LatticeKind {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Cubic),
            1 => Some(Self::Hexagonal),
            2 => Some(Self::Tetragonal),
            3 => Some(Self::Orthorhombic),
            4 => Some(Self::Amorphous),
            _ => None,
        }
    }
    /// Packing-efficiency modifier applied to density predictions (1.0 = ideal).
    pub fn packing_factor(self) -> f64 {
        match self {
            LatticeKind::Cubic => 0.74,
            LatticeKind::Hexagonal => 0.74,
            LatticeKind::Tetragonal => 0.70,
            LatticeKind::Orthorhombic => 0.68,
            LatticeKind::Amorphous => 0.64,
        }
    }
}

/// A candidate atomic lattice: composition, crystallography, and supercell size.
///
/// This is the `topology` field of a [`Hypothesis`](crate::hypothesis::Hypothesis).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LatticeGraph {
    pub kind: LatticeKind,
    pub composition: Composition,
    /// Unit-cell lattice constant (nm).
    pub lattice_constant: f64,
    /// Number of unit cells replicated along each crystallographic axis.
    pub repetitions: (u8, u8, u8),
    /// Average bond-order factor (0..1) modulating strength & conductivity.
    pub bond_order: f64,
}

impl LatticeGraph {
    /// Total number of atomic nodes across the supercell.
    pub fn node_count(&self) -> u64 {
        let r = self.repetitions;
        (r.0 as u64).max(1) * (r.1 as u64).max(1) * (r.2 as u64).max(1)
    }

    /// Physical volume of the synthesized part (m³).
    ///
    /// The fabricated part is a macroscopic bulk sample (1 cm³), independent of
    /// the internal supercell repetition count, which only refines structure.
    /// `lattice_constant` remains the nm-scale unit cell; the macroscopic volume
    /// keeps predicted masses in a realistic kg range so that the "lower mass"
    /// objective and the thermodynamic energy/exothermic checks are meaningful.
    pub fn volume_m3(&self) -> f64 {
        const MACRO_VOLUME_M3: f64 = 1e-6; // 1 cm³ bulk sample
        MACRO_VOLUME_M3
    }

    /// Predict the physical manifestation using rule-of-mixtures over composition
    /// modified by lattice geometry. This is the *theoretical* manifest that
    /// `logos` verifies and `aisthesis` later reconciles against measurement.
    pub fn predict_manifest(&self) -> PhysicalManifest {
        use PropertyKey::*;
        let mut acc = PhysicalManifest::new();
        let total = self.composition.total().max(1e-6);

        for key in [
            ThermalConductivity,
            Density,
            TensileStrength,
            MeltingPoint,
            ElectricalConductivity,
        ] {
            let mut v = 0.0;
            for (e, f) in self.composition.iter() {
                if let Some(base) = e.intrinsic().get(key) {
                    v += base * f;
                }
            }
            v /= total;
            // Geometry modifiers.
            match key {
                Density => v *= self.kind.packing_factor(),
                TensileStrength => v *= 0.5 + 0.5 * self.bond_order,
                ThermalConductivity => v *= 0.6 + 0.4 * self.bond_order,
                ElectricalConductivity => v *= 0.4 + 0.6 * self.bond_order,
                _ => {}
            }
            acc.insert(key, v);
        }
        // Mass from volume and density.
        let density = acc.get(Density).unwrap_or(0.0);
        acc.insert(Mass, density * self.volume_m3());
        // Synthesis cost heuristic: more nodes and higher melting point cost more.
        let cost = (self.node_count() as f64).ln().max(0.0) / 30.0
            + acc.get(MeltingPoint).unwrap_or(0.0) / 4000.0;
        acc.insert(SynthesisCost, cost.min(1.0));
        acc
    }
}
