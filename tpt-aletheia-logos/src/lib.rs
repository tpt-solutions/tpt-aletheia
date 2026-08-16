//! `tpt-aletheia-logos` — the self-contained, dependently-typed-style formal
//! verification kernel. No external SMT solver; verification is a bounded,
//! rule-based proof search.

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

pub mod hash;
pub mod kernel;
pub mod rules;

pub use kernel::{ProofKernel, DEFAULT_BUDGET};
pub use rules::{
    check_melting, check_sanity, check_structural, check_thermo_energy, check_thermo_exothermic,
    RUNAWAY_THRESHOLD, R_ENERGY, R_EXOTHERMIC, R_MELTING, R_SANITY, R_STRUCTURAL,
};

use tpt_aletheia_core::{BoundaryConditions, EpistemicErrorVector, Hypothesis, VerificationStatus};

/// Anything that can be formally verified and then corrected from empirical error.
///
/// Defined (and implemented) here so that the trait is local to `tpt-aletheia-logos`,
/// allowing it to be implemented for the foreign `Hypothesis` type from
/// `tpt-aletheia-core` under Rust's orphan rules.
pub trait ProvablePhysicalLaw {
    /// Verify the law/structure under the given boundary conditions.
    fn verify(&self, boundary_conditions: &BoundaryConditions) -> VerificationStatus;
    /// Fold an observed epistemic error vector back into the internal model.
    fn update_axiom(&mut self, error_vector: &EpistemicErrorVector);
}

impl ProvablePhysicalLaw for Hypothesis {
    /// Verify this hypothesis under the given boundary conditions using the
    /// default proof kernel.
    fn verify(&self, boundary_conditions: &BoundaryConditions) -> VerificationStatus {
        ProofKernel::default().verify(self, boundary_conditions)
    }

    /// Fold an observed epistemic error vector back into the hypothesis' own
    /// expected manifest — the hypothesis learns from empirical reality.
    fn update_axiom(&mut self, error_vector: &EpistemicErrorVector) {
        for (k, v) in error_vector.measured_manifest.iter() {
            let cur = self.expected_properties.get(k).unwrap_or(v);
            self.expected_properties.insert(k, cur + 0.5 * (v - cur));
        }
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::rules::{
        check_melting, check_sanity, check_structural, check_thermo_energy, check_thermo_exothermic,
    };
    use tpt_aletheia_core::{
        BoundaryConditions, Composition, Element, Hypothesis, LatticeGraph, LatticeKind,
        PhysicalManifest, ProofHash, PropertyKey, RejectionKind, Uuid,
    };

    // Tiny deterministic PRNG for randomized soundness testing.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0
        }
        fn f(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (self.next() >> 11) as f64 / (1u64 << 53) as f64 * (hi - lo)
        }
        fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
            &items[self.next() as usize % items.len()]
        }
    }

    fn boundary() -> BoundaryConditions {
        let mut bc = BoundaryConditions::new();
        bc.insert(PropertyKey::EnergyBudget, 1e12);
        bc.insert(PropertyKey::MaxApplicableForce, 1.5e8);
        bc.insert(PropertyKey::AmbientTemperature, 300.0);
        bc
    }

    fn random_hypothesis(rng: &mut Lcg) -> Hypothesis {
        let mut comp = Composition::new();
        let e1 = *rng.pick(&Element::ALL);
        let e2 = *rng.pick(&Element::ALL);
        comp.set(e1, rng.f(0.2, 0.8));
        comp.set(e2, 1.0 - comp.get(e1));
        let kinds = [
            LatticeKind::Cubic,
            LatticeKind::Hexagonal,
            LatticeKind::Tetragonal,
            LatticeKind::Orthorhombic,
            LatticeKind::Amorphous,
        ];
        let g = LatticeGraph {
            kind: *rng.pick(&kinds),
            composition: comp,
            lattice_constant: rng.f(0.2, 1.0),
            repetitions: (
                rng.f(1.0, 8.0) as u8,
                rng.f(1.0, 8.0) as u8,
                rng.f(1.0, 8.0) as u8,
            ),
            bond_order: rng.f(0.05, 0.99),
        };
        let expected = g.predict_manifest();
        Hypothesis {
            id: Uuid::new(),
            topology: g,
            expected_properties: expected,
            proof_dependency: ProofHash(0),
        }
    }

    // Soundness: every proven hypothesis must satisfy all verification rules.
    #[test]
    fn proven_implies_all_rules_hold() {
        let mut rng = Lcg(0x1234_5678);
        let bc = boundary();
        let kernel = ProofKernel::default();
        let mut proven_count = 0;
        for _ in 0..2000 {
            let h = random_hypothesis(&mut rng);
            if let VerificationStatus::Proven(cert) = kernel.verify(&h, &bc) {
                proven_count += 1;
                let g = &cert.accepted;
                let m: PhysicalManifest = g.predict_manifest();
                assert!(check_sanity(&m).is_ok(), "sanity failed on proven");
                assert!(
                    check_thermo_energy(&m, &bc).is_ok(),
                    "energy failed on proven"
                );
                assert!(
                    check_thermo_exothermic(g, &m, &bc).is_ok(),
                    "exothermic failed on proven"
                );
                assert!(
                    check_structural(g, &m, &bc).is_ok(),
                    "structural failed on proven"
                );
                assert!(check_melting(&m, &bc).is_ok(), "melting failed on proven");
            }
        }
        // The randomized space must contain at least some provable structures.
        assert!(proven_count > 0, "no proven hypotheses found in sample");
    }

    #[test]
    fn verification_is_deterministic() {
        let mut rng = Lcg(0xBEEF);
        let bc = boundary();
        let kernel = ProofKernel::default();
        let h = random_hypothesis(&mut rng);
        assert_eq!(kernel.verify(&h, &bc), kernel.verify(&h, &bc));
    }

    #[test]
    fn weak_material_is_rejected_structurally() {
        let bc = boundary();
        let mut comp = Composition::new();
        comp.set(Element::Hydrogen, 1.0); // tensile strength 0
        let g = LatticeGraph {
            kind: LatticeKind::Cubic,
            composition: comp,
            lattice_constant: 0.5,
            repetitions: (2, 2, 2),
            bond_order: 0.5,
        };
        let h = Hypothesis {
            id: Uuid::new(),
            topology: g,
            expected_properties: g.predict_manifest(),
            proof_dependency: ProofHash(0),
        };
        match ProofKernel::default().verify(&h, &bc) {
            VerificationStatus::Rejected(r) => assert_eq!(r.kind, RejectionKind::Structural),
            other => panic!("expected structural rejection, got {other:?}"),
        }
    }
}
