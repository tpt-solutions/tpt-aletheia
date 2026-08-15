//! Physical axioms: foundational constants, thermodynamic limits, and
//! material-property correction factors held by the knowledge substrate.

use tpt_aletheia_core::{Element, FixedString, PhysicalManifest, PropertyKey};

/// Classifies the role an axiom plays in the substrate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum AxiomCategory {
    /// A fundamental constant (e.g. ambient-pressure reference).
    Constant = 0,
    /// A thermodynamic safety limit (e.g. max allowable exothermic rate).
    ThermodynamicLimit = 1,
    /// A material property used to scale predictions.
    MaterialProperty = 2,
}

impl AxiomCategory {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
    pub const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::ThermodynamicLimit,
            2 => Self::MaterialProperty,
            _ => Self::Constant,
        }
    }
}

/// A single foundational physical axiom currently believed true by the system.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PhysicalAxiom {
    pub id: tpt_aletheia_core::Uuid,
    pub label: FixedString<32>,
    pub value: f64,
    pub unit: FixedString<16>,
    pub category: AxiomCategory,
}

impl PhysicalAxiom {
    pub fn new(
        id: tpt_aletheia_core::Uuid,
        label: &str,
        value: f64,
        unit: &str,
        category: AxiomCategory,
    ) -> Self {
        PhysicalAxiom {
            id,
            label: FixedString::from_str(label),
            value,
            unit: FixedString::from_str(unit),
            category,
        }
    }
}

/// A bounded table of multiplicative correction factors applied to element
/// intrinsic properties during prediction. Defaults to `1.0` (no correction).
///
/// This is the machinery that makes the loop *learn*: `aisthesis` rewrites
/// these factors, and `episteme`'s predictor folds them back into every
/// subsequent prediction.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CorrectionStore {
    elems: [Option<Element>; 64],
    keys: [Option<PropertyKey>; 64],
    factors: [f64; 64],
    len: usize,
}

impl CorrectionStore {
    pub const fn new() -> Self {
        CorrectionStore {
            elems: [None; 64],
            keys: [None; 64],
            factors: [1.0; 64],
            len: 0,
        }
    }

    fn index_of(&self, e: Element, k: PropertyKey) -> Option<usize> {
        (0..self.len).find(|&i| self.elems[i] == Some(e) && self.keys[i] == Some(k))
    }

    /// Get the current correction factor (defaults to 1.0).
    pub fn get(&self, e: Element, k: PropertyKey) -> f64 {
        self.index_of(e, k).map(|i| self.factors[i]).unwrap_or(1.0)
    }

    /// Set a correction factor, registering a new slot if needed (bounded to 64).
    pub fn set(&mut self, e: Element, k: PropertyKey, factor: f64) -> bool {
        if let Some(i) = self.index_of(e, k) {
            self.factors[i] = factor;
            return true;
        }
        if self.len >= 64 {
            return false;
        }
        self.elems[self.len] = Some(e);
        self.keys[self.len] = Some(k);
        self.factors[self.len] = factor;
        self.len += 1;
        true
    }

    /// Reset every factor to `1.0`.
    pub fn reset(&mut self) {
        self.factors = [1.0; 64];
        self.len = 0;
        self.elems = [None; 64];
        self.keys = [None; 64];
    }
}

impl Default for CorrectionStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Apply the correction store to a base manifest, scaling each property by the
/// geometric mean of its composition's element correction factors. Corrections
/// are applied to every property key that carries one (so e.g. mass corrections
/// learned by `aisthesis` are actually folded back into predictions).
pub fn apply_corrections(
    base: &PhysicalManifest,
    composition: &tpt_aletheia_core::Composition,
    corrections: &CorrectionStore,
) -> PhysicalManifest {
    let mut out = *base;
    let total = composition.total().max(1e-6);
    for key in PropertyKey::all() {
        let mut log_sum = 0.0;
        let mut any = false;
        for (e, f) in composition.iter() {
            let c = corrections.get(e, key);
            if (c - 1.0).abs() > 1e-12 {
                log_sum += f * c.ln();
                any = true;
            }
        }
        if any {
            let factor = (log_sum / total).exp();
            if let Some(v) = base.get(key) {
                out.insert(key, v * factor);
            }
        }
    }
    out
}
