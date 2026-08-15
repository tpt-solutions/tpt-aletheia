//! Hypothesis generation: symbolic regression, evolutionary topology search, and
//! constrained random-walk, with steering from `logos` rejection reasons.

use tpt_aletheia_core::RejectionReason;
use tpt_aletheia_core::{
    Composition, Element, Hypothesis, LatticeGraph, LatticeKind, ProofHash, PropertyKey, Uuid,
};
use tpt_aletheia_episteme::{Episteme, EventStore, Target};

use crate::rng::Rng;

/// Fitness of a candidate lattice relative to the desired targets. Higher is
/// better. Returns 0 if any target property is non-positive.
pub fn fitness<S: EventStore>(epi: &Episteme<S>, g: &LatticeGraph, targets: &[Target]) -> f64 {
    let m = epi.predict(g);
    let mut log_fit = 0.0f64;
    for t in targets {
        let v = m.get(t.key).unwrap_or(0.0);
        if v <= 0.0 {
            return 0.0;
        }
        // For Mass, lower is better; everything else higher is better.
        let ratio = if t.key == PropertyKey::Mass {
            (t.desired / v).clamp(0.0, 4.0)
        } else {
            (v / t.desired).clamp(0.0, 4.0)
        };
        log_fit += ratio.ln();
    }
    log_fit.exp()
}

/// Construct a probe lattice for a composition (fixed geometry) used by the
/// symbolic-regression coordinate descent.
pub fn probe_lattice(comp: &Composition) -> LatticeGraph {
    LatticeGraph {
        kind: LatticeKind::Cubic,
        composition: *comp,
        lattice_constant: 0.4,
        repetitions: (2, 2, 2),
        bond_order: 0.7,
    }
}

/// Symbolic regression: fit a parametric composition to the target manifest via
/// coordinate descent, treating `episteme.predict` as the (unknown) ground
/// function to approximate.
pub fn symbolic_regression<S: EventStore>(
    epi: &Episteme<S>,
    targets: &[Target],
    rng: &mut Rng,
) -> LatticeGraph {
    let mut comp = Composition::new();
    comp.set(*rng.pick(&Element::ALL), 0.6);
    comp.set(*rng.pick(&Element::ALL), 0.4);
    let mut best = probe_lattice(&comp);
    let mut best_fit = fitness(epi, &best, targets);

    for _ in 0..300 {
        let mut cand = comp;
        // Perturb the two dominant fractions.
        if rng.chance(0.5) {
            let e = *rng.pick(&Element::ALL);
            let f = rng.range(0.05, 0.95);
            cand.set(e, f);
        } else {
            // Re-normalize composition.
            let (e1, _) = cand.iter().next().unwrap_or((Element::Carbon, 0.5));
            let (e2, _) = cand.iter().nth(1).unwrap_or((Element::Silicon, 0.5));
            let a = rng.range(0.1, 0.9);
            cand.set(e1, a);
            cand.set(e2, 1.0 - a);
        }
        let probe = probe_lattice(&cand);
        let fit = fitness(epi, &probe, targets);
        if fit > best_fit {
            best_fit = fit;
            comp = cand;
            best = probe;
        }
    }
    best
}

/// Apply a rejection-feedback-biased mutation to a lattice.
pub fn mutate<S: EventStore>(
    epi: &Episteme<S>,
    g: &LatticeGraph,
    rng: &mut Rng,
    bias: Option<&RejectionReason>,
) -> LatticeGraph {
    let mut ng = *g;
    let spread = match bias.map(|b| b.kind) {
        Some(tpt_aletheia_core::RejectionKind::BoundedTime) => 1.0, // broaden search
        _ => 0.3,
    };

    // Geometry mutations.
    match bias.map(|b| b.kind) {
        Some(tpt_aletheia_core::RejectionKind::Structural) => {
            // Raise bond order: tensile strength scales with bond order.
            ng.bond_order = (ng.bond_order + 0.15).clamp(0.05, 0.99);
        }
        Some(tpt_aletheia_core::RejectionKind::Thermodynamic) => {
            // Lower bond order: exothermic rate scales with bond order.
            ng.bond_order = (ng.bond_order - 0.15).clamp(0.05, 0.99);
        }
        _ => {
            if rng.chance(spread) {
                let s = if rng.chance(0.5) { 2u8 } else { 1u8 };
                ng.repetitions = (
                    (ng.repetitions.0 as u16 * s as u16).clamp(1, 16) as u8,
                    (ng.repetitions.1 as u16 * s as u16).clamp(1, 16) as u8,
                    (ng.repetitions.2 as u16 * s as u16).clamp(1, 16) as u8,
                );
            }
        }
    }

    if rng.chance(0.4) {
        ng.kind = *rng.pick(&[
            LatticeKind::Cubic,
            LatticeKind::Hexagonal,
            LatticeKind::Tetragonal,
            LatticeKind::Orthorhombic,
            LatticeKind::Amorphous,
        ]);
    }
    if rng.chance(0.5) {
        ng.bond_order = (ng.bond_order + rng.range(-spread, spread)).clamp(0.05, 0.99);
    }
    if rng.chance(0.5) {
        ng.lattice_constant = (ng.lattice_constant + rng.range(-0.1, 0.1)).clamp(0.2, 1.2);
    }
    // Composition mutation.
    if rng.chance(0.5) {
        let e = *rng.pick(&Element::ALL);
        let total = ng.composition.total().max(1e-6);
        let cur = ng.composition.get(e);
        let nv = (cur + rng.range(-spread, spread) * total).clamp(0.0, 1.0);
        ng.composition.set(e, nv);
        // Re-normalize to sum ~1.
        let mut sum = 0.0;
        let mut elems = [Element::Carbon; 6];
        let mut fracs = [0.0f64; 6];
        let mut n = 0;
        for (el, f) in ng.composition.iter() {
            elems[n] = el;
            fracs[n] = f;
            sum += f;
            n += 1;
        }
        if sum > 0.0 {
            for i in 0..n {
                ng.composition.set(elems[i], fracs[i] / sum);
            }
        }
    }
    let _ = epi;
    ng
}

/// Evolutionary topology search: maintain a population, select by fitness, and
/// produce mutated offspring biased by any rejection feedback.
pub fn evolutionary_search<S: EventStore>(
    epi: &Episteme<S>,
    targets: &[Target],
    rng: &mut Rng,
    base: &LatticeGraph,
    pop_size: usize,
    generations: usize,
    bias: Option<&RejectionReason>,
) -> std::vec::Vec<LatticeGraph> {
    let mut pop: std::vec::Vec<LatticeGraph> = (0..pop_size)
        .map(|i| {
            if i == 0 {
                *base
            } else {
                mutate(epi, base, rng, bias)
            }
        })
        .collect();

    for _ in 0..generations {
        // Rank by fitness.
        let mut ranked: std::vec::Vec<(f64, usize)> = pop
            .iter()
            .enumerate()
            .map(|(i, g)| (fitness(epi, g, targets), i))
            .collect();
        ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

        let mut next = std::vec::Vec::with_capacity(pop_size);
        // Elitism: keep the best two.
        next.push(pop[ranked[0].1]);
        if pop_size > 1 {
            next.push(pop[ranked[1 % pop_size].1]);
        }
        while next.len() < pop_size {
            // Tournament selection of two parents.
            let p1 = pop[rng.pick(&ranked).1];
            let p2 = pop[rng.pick(&ranked).1];
            let parent = if fitness(epi, &p1, targets) >= fitness(epi, &p2, targets) {
                p1
            } else {
                p2
            };
            next.push(mutate(epi, &parent, rng, bias));
        }
        pop = next;
    }
    pop
}

/// Constrained random walk from a starting lattice.
pub fn random_walk<S: EventStore>(
    epi: &Episteme<S>,
    start: &LatticeGraph,
    rng: &mut Rng,
    steps: usize,
    bias: Option<&RejectionReason>,
) -> LatticeGraph {
    let mut cur = *start;
    for _ in 0..steps {
        cur = mutate(epi, &cur, rng, bias);
    }
    cur
}

/// Convert a candidate lattice into a full [`Hypothesis`] using the substrate's
/// current (correction-aware) prediction.
pub fn to_hypothesis<S: EventStore>(epi: &Episteme<S>, g: &LatticeGraph) -> Hypothesis {
    Hypothesis {
        id: Uuid::new(),
        topology: *g,
        expected_properties: epi.predict(g),
        proof_dependency: ProofHash::ZERO,
    }
}
