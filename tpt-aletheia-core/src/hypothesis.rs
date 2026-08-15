//! The `Hypothesis` type and proof references.

use crate::id::Uuid;
use crate::properties::PhysicalManifest;
use crate::topology::LatticeGraph;

/// A content-addressed reference to a proof object produced by `logos`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct ProofHash(pub u64);

impl ProofHash {
    pub const ZERO: ProofHash = ProofHash(0);
}

#[cfg(feature = "std")]
impl core::fmt::Display for ProofHash {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "proof:{:016x}", self.0)
    }
}

/// A proposed physical structure or law, exactly as specified in the design doc.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hypothesis {
    pub id: Uuid,
    pub topology: LatticeGraph,
    pub expected_properties: PhysicalManifest,
    pub proof_dependency: ProofHash,
}
