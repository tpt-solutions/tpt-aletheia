//! The bounded proof-search kernel.
//!
//! Verification is a small bounded search over candidate geometries: a base
//! lattice is scaled (supercell size) and its bond order is escalated within a
//! step budget, and each candidate is checked against the [`rules`]. The first
//! provable candidate yields a [`ProofCertificate`] carrying the *accepted*
//! lattice; a decisive non-structural rejection short-circuits; an exhausted
//! budget yields a `BoundedTime` rejection fed back to `nous`.

use tpt_aletheia_core::{
    BoundaryConditions, Hypothesis, LatticeGraph, ProofCertificate, RejectionKind, RejectionReason,
    VerificationStatus,
};

use crate::hash::{hash_bc, hash_hypothesis_bc};
use crate::rules::{
    check_melting, check_sanity, check_structural, check_thermo_energy, check_thermo_exothermic,
    R_ENERGY, R_EXOTHERMIC, R_MELTING, R_SANITY, R_STRUCTURAL,
};

/// Default step budget for the bounded proof search.
pub const DEFAULT_BUDGET: u32 = 16;

/// Supercell scaling factors tried by the search (capped at 64 per axis).
const SCALES: [u8; 6] = [1, 2, 3, 4, 6, 8];

/// Bond-order escalation deltas tried per scale. Raising bond order raises tensile
/// strength (so it can cure a `Structural` rejection), while lowering it reduces
/// the runaway-exothermic rate.
const BOND_BOOSTS: [f64; 4] = [0.0, 0.1, 0.2, 0.3];

/// The formal verification kernel.
#[derive(Clone, Copy, Debug)]
pub struct ProofKernel {
    pub step_budget: u32,
}

impl Default for ProofKernel {
    fn default() -> Self {
        ProofKernel {
            step_budget: DEFAULT_BUDGET,
        }
    }
}

impl ProofKernel {
    pub fn new(step_budget: u32) -> Self {
        ProofKernel { step_budget }
    }

    /// Verify a hypothesis under the given boundary conditions, returning the
    /// verification status. On success the returned certificate carries the exact
    /// accepted lattice that should be fabricated.
    pub fn verify(&self, h: &Hypothesis, bc: &BoundaryConditions) -> VerificationStatus {
        let ph = hash_hypothesis_bc(h, bc);
        let base = h.topology;
        let take = (self.step_budget as usize).max(1);

        let mut last_structural: Option<RejectionReason> = None;
        let mut attempts = 0usize;

        'search: for &s in &SCALES {
            for &db in &BOND_BOOSTS {
                if attempts >= take {
                    break 'search;
                }
                attempts += 1;
                let cand = candidate_lattice(base, s, db);
                match prove(&cand, bc) {
                    Ok(trace) => {
                        let mut cert = ProofCertificate::new(ph, hash_bc(bc), cand);
                        for &r in trace.iter() {
                            if r != 0 {
                                cert.push_rule(r);
                            }
                        }
                        return VerificationStatus::Proven(cert);
                    }
                    Err(rej) => {
                        // Only a structural failure can be cured by escalation.
                        if rej.kind != RejectionKind::Structural {
                            return VerificationStatus::Rejected(rej);
                        }
                        if last_structural.is_none() {
                            last_structural = Some(rej);
                        }
                    }
                }
            }
        }

        // Exhausted the budget without a proof.
        match last_structural {
            Some(r) => VerificationStatus::Rejected(r),
            None => VerificationStatus::Rejected(RejectionReason::new(
                RejectionKind::BoundedTime,
                "proof search exhausted budget",
            )),
        }
    }
}

/// Scale a lattice's supercell repetitions by `s`, capping each axis at 64.
fn scale_lattice(g: LatticeGraph, s: u8) -> LatticeGraph {
    let cap = |v: u8| (v as u16 * s as u16).min(64) as u8;
    LatticeGraph {
        repetitions: (
            cap(g.repetitions.0),
            cap(g.repetitions.1),
            cap(g.repetitions.2),
        ),
        ..g
    }
}

/// Produce a search candidate: supercell-scaled with an escalated bond order.
fn candidate_lattice(g: LatticeGraph, scale: u8, bond_boost: f64) -> LatticeGraph {
    let mut ng = scale_lattice(g, scale);
    ng.bond_order = (ng.bond_order + bond_boost).clamp(0.05, 0.99);
    ng
}

/// Attempt to prove a single candidate. Returns the rule trace on success.
fn prove(cand: &LatticeGraph, bc: &BoundaryConditions) -> Result<[u16; 8], RejectionReason> {
    let m = cand.predict_manifest();
    let mut trace = [0u16; 8];
    let push = |t: &mut [u16; 8], id: u16| {
        if let Some(slot) = t.iter_mut().find(|x| **x == 0) {
            *slot = id;
        }
    };
    check_sanity(&m)?;
    push(&mut trace, R_SANITY);
    check_thermo_energy(&m, bc)?;
    push(&mut trace, R_ENERGY);
    check_thermo_exothermic(cand, &m, bc)?;
    push(&mut trace, R_EXOTHERMIC);
    check_structural(cand, &m, bc)?;
    push(&mut trace, R_STRUCTURAL);
    check_melting(&m, bc)?;
    push(&mut trace, R_MELTING);
    Ok(trace)
}
