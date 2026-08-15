//! Verification status, proof certificates, rejection reasons, and the
//! epistemic error vector.

use crate::hypothesis::ProofHash;
use crate::id::Uuid;
use crate::properties::PhysicalManifest;
use crate::text::FixedString;
use crate::topology::LatticeGraph;

/// Category of proof failure, used by `nous` to steer subsequent search.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(u8)]
pub enum RejectionKind {
    /// Violation of energy conservation or runaway exothermic bound.
    Thermodynamic = 0,
    /// Failure of finite-element-style structural stress proof.
    Structural = 1,
    /// Bounded proof search exhausted its time budget without a proof.
    BoundedTime = 2,
    /// Any other (e.g. malformed hypothesis) rejection.
    Other = 3,
}

impl RejectionKind {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }
    pub const fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Thermodynamic,
            1 => Self::Structural,
            2 => Self::BoundedTime,
            _ => Self::Other,
        }
    }
}

/// A human/agent-readable explanation attached to a rejected hypothesis.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RejectionReason {
    pub kind: RejectionKind,
    pub detail: FixedString<64>,
}

impl RejectionReason {
    pub fn new(kind: RejectionKind, detail: &str) -> Self {
        RejectionReason {
            kind,
            detail: FixedString::from_str(detail),
        }
    }
}

/// A proof certificate emitted by `logos` for a verified hypothesis.
///
/// The `trace` is a bounded record of the verification rules applied, enabling
/// auditability and replay without storing the full proof term.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ProofCertificate {
    pub hash: ProofHash,
    pub boundary_hash: u64,
    /// The concrete lattice that was actually proven. The orchestrator fabricates
    /// *this* structure, so the certificate always corresponds to the built artifact.
    pub accepted: LatticeGraph,
    trace: [u16; 8],
    trace_len: usize,
}

impl ProofCertificate {
    pub fn new(hash: ProofHash, boundary_hash: u64, accepted: LatticeGraph) -> Self {
        ProofCertificate {
            hash,
            boundary_hash,
            accepted,
            trace: [0; 8],
            trace_len: 0,
        }
    }

    /// Record an applied rule id (bounded to 8 entries).
    pub fn push_rule(&mut self, rule: u16) -> bool {
        if self.trace_len >= 8 {
            return false;
        }
        self.trace[self.trace_len] = rule;
        self.trace_len += 1;
        true
    }

    pub fn trace(&self) -> &[u16] {
        &self.trace[..self.trace_len]
    }
}

/// The mathematical guarantee required before fabrication.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum VerificationStatus {
    Unproven,
    Proven(ProofCertificate),
    Rejected(RejectionReason),
}

/// The core reconciliation metric: the delta between proven theory and measured
/// reality for a single experiment.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct EpistemicErrorVector {
    pub hypothesis_id: Uuid,
    pub theoretical_manifest: PhysicalManifest,
    pub measured_manifest: PhysicalManifest,
    /// Relative L2 distance over the intersection of measured properties.
    pub delta: f64,
}
