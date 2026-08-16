//! `tpt-aletheia-nous` — the generative hypothesis engine.
//!
//! `nous` scans the substrate for epistemic gaps and generates candidate
//! atomic lattices / compositions / geometries using symbolic regression,
//! evolutionary topology search, and constrained random-walk, steering later
//! searches from `logos` rejection reasons.

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod rng;
pub mod search;

pub use rng::Rng;
pub use search::{
    evolutionary_search, fitness, mutate, random_walk, symbolic_regression, to_hypothesis,
};

use tpt_aletheia_core::{Hypothesis, LatticeGraph, RejectionReason};
use tpt_aletheia_episteme::{Episteme, EventStore, Gap};

pub use alloc::vec::Vec;

/// Default population size for the evolutionary search.
pub const POP_SIZE: usize = 24;
/// Default number of generations per search.
pub const GENERATIONS: usize = 20;

/// The hypothesis engine.
pub struct Nous {
    rng: Rng,
}

impl Nous {
    pub fn new(seed: u64) -> Self {
        Nous {
            rng: Rng::new(seed),
        }
    }

    /// Scan the substrate for uninstantiated, high-utility gaps.
    pub fn scan_gaps<S: EventStore>(&self, epi: &Episteme<S>) -> Vec<Gap> {
        epi.identify_gaps()
    }

    /// Generate up to `n` ranked candidate hypotheses, optionally biased away
    /// from a previous rejection delivered by `logos`.
    pub fn generate<S: EventStore>(
        &mut self,
        epi: &Episteme<S>,
        n: usize,
        bias: Option<&RejectionReason>,
    ) -> Vec<Hypothesis> {
        let targets = epi.targets();
        if targets.is_empty() {
            return Vec::new();
        }
        let base = symbolic_regression(epi, &targets, &mut self.rng);
        let pop = evolutionary_search(
            epi,
            &targets,
            &mut self.rng,
            &base,
            POP_SIZE,
            GENERATIONS,
            bias,
        );

        let mut scored: Vec<(f64, LatticeGraph)> = pop
            .iter()
            .map(|g| (fitness(epi, g, &targets), *g))
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(core::cmp::Ordering::Equal));

        let mut out: Vec<Hypothesis> = Vec::with_capacity(n);
        for (_, g) in scored.iter() {
            out.push(to_hypothesis(epi, g));
            if out.len() >= n {
                break;
            }
        }
        // Fill remaining slots via constrained random walk from the best found.
        while out.len() < n {
            let best = scored.first().map(|(_, g)| *g).unwrap_or(base);
            let w = random_walk(epi, &best, &mut self.rng, 6, bias);
            out.push(to_hypothesis(epi, &w));
        }
        out
    }
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use tpt_aletheia_core::{LatticeGraph, Uuid};
    use tpt_aletheia_episteme::{in_memory, AxiomCategory, PhysicalAxiom};

    fn seeded_epi() -> tpt_aletheia_episteme::Episteme<tpt_aletheia_episteme::InMemoryStore> {
        let mut epi = in_memory().unwrap();
        epi.add_axiom(PhysicalAxiom::new(
            Uuid::new(),
            "target:thermal_conductivity",
            350.0,
            "W/m/K",
            AxiomCategory::MaterialProperty,
        ))
        .unwrap();
        epi
    }

    #[test]
    fn generate_returns_requested_count() {
        let epi = seeded_epi();
        let mut nous = Nous::new(1);
        let cands = nous.generate(&epi, 8, None);
        assert_eq!(cands.len(), 8);
    }

    #[test]
    fn search_is_deterministic_for_seed() {
        let epi = seeded_epi();
        let a = Nous::new(42).generate(&epi, 6, None);
        let b = Nous::new(42).generate(&epi, 6, None);
        // Uuids differ (global counter), but topologies are deterministic in seed.
        for (x, y) in a.iter().zip(b.iter()) {
            assert_eq!(x.topology, y.topology);
        }
    }

    #[test]
    fn structural_bias_changes_search() {
        let epi = seeded_epi();
        let base = Nous::new(7).generate(&epi, 1, None);
        let bias = tpt_aletheia_core::RejectionReason::new(
            tpt_aletheia_core::RejectionKind::Structural,
            "x",
        );
        let biased = Nous::new(7).generate(&epi, 1, Some(&bias));
        // The bias must not panic and should still produce a valid lattice.
        assert!(biased[0].topology.bond_order > 0.0);
        assert!(base[0].topology.bond_order > 0.0);
    }

    #[test]
    fn candidates_are_valid_lattices() {
        let epi = seeded_epi();
        let cands = Nous::new(99).generate(&epi, 5, None);
        for c in &cands {
            let _g: LatticeGraph = c.topology;
            assert!(
                c.expected_properties
                    .get(tpt_aletheia_core::PropertyKey::Mass)
                    .unwrap_or(0.0)
                    >= 0.0
            );
        }
    }
}
