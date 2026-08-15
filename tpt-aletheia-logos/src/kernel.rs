//! The bounded proof-search kernel.
//!
//! Verification is a small bounded search over candidate geometries: a base
//! lattice is scaled (supercell size) within a step budget, and each candidate
//! is checked against the [`rules`]. The first provable candidate yields a
//! [`ProofCertificate`]; a decisive non-structural rejection short-circuits; an
//! exhausted budget yields a `BoundedTime` rejection fed back to `nous`.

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
    /// verification status (proven, rejected, or bounded-time-exhausted).
    pub fn verify(&self, h: &Hypothesis, bc: &BoundaryConditions) -> VerificationStatus {
        let ph = hash_hypothesis_bc(h, bc);
        let base = h.topology;
        let scales: [u8; 6] = [1, 2, 3, 4, 6, 8];
        let take = (self.step_budget as usize).min(scales.len());
        let exhausted = take < scales.len();
        let mut last_structural: Option<RejectionReason> = None;

        for &s in &scales[..take] {
            let cand = scale_lattice(base, s);
            match prove(&cand, bc) {
                Ok(trace) => {
                    let mut cert = ProofCertificate::new(ph, hash_bc(bc));
                    for &r in trace.iter() {
                        if r != 0 {
                            cert.push_rule(r);
                        }
                    }
                    return VerificationStatus::Proven(cert);
                }
                Err(rej) => {
                    // Only a structural failure can be cured by scaling.
                    if rej.kind != RejectionKind::Structural {
                        return VerificationStatus::Rejected(rej);
                    }
                    if last_structural.is_none() {
                        last_structural = Some(rej);
                    }
                }
            }
        }

        if exhausted && last_structural.is_none() {
            return VerificationStatus::Rejected(RejectionReason::new(
                RejectionKind::BoundedTime,
                "proof search exhausted budget",
            ));
        }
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
