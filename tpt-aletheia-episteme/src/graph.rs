//! The in-memory hypergraph state: a pure fold over [`Event`]s, plus the
//! query APIs used by `nous` and `aisthesis`.

use crate::axiom::{apply_corrections, CorrectionStore, PhysicalAxiom};
use crate::event::{Event, ExperimentalDelta};
use tpt_aletheia_core::{
    Hypothesis, LatticeGraph, PhysicalManifest, PropertyKey, Uuid, VerificationStatus,
};

/// A desired improvement target derived from the axiom set.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Target {
    pub key: PropertyKey,
    pub desired: f64,
}

/// A hypothesis-level gap: high predicted utility that has not yet been
/// physically instantiated (no experiment recorded).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Gap {
    pub hypothesis_id: Uuid,
    pub utility: f64,
    pub instantiated: bool,
}

/// Monotonic scalar utility of a predicted physical manifest, used for gap
/// ranking. Higher is better (conductivity, strength up; mass, cost down).
pub fn manifest_utility(m: &PhysicalManifest) -> f64 {
    use PropertyKey::*;
    let tc = m.get(ThermalConductivity).unwrap_or(0.0);
    let mass = m.get(Mass).unwrap_or(1e-9).max(1e-9);
    let ts = m.get(TensileStrength).unwrap_or(0.0);
    let cost = m.get(SynthesisCost).unwrap_or(0.5).max(1e-3);
    let mass_term = mass.ln().max(1.0);
    (tc * ts.sqrt()) / (mass_term * cost)
}

/// The live substrate: a fold of the event log.
#[derive(Clone, Debug)]
pub struct Hypergraph {
    pub axioms: std::vec::Vec<PhysicalAxiom>,
    pub corrections: CorrectionStore,
    pub hypotheses: std::vec::Vec<Hypothesis>,
    pub experiments: std::vec::Vec<ExperimentalDelta>,
    pub verifications: std::vec::Vec<(Uuid, VerificationStatus)>,
}

impl Default for Hypergraph {
    fn default() -> Self {
        Self::new()
    }
}

impl Hypergraph {
    pub fn new() -> Self {
        Hypergraph {
            axioms: Vec::new(),
            corrections: CorrectionStore::new(),
            hypotheses: Vec::new(),
            experiments: Vec::new(),
            verifications: Vec::new(),
        }
    }

    /// Fold a single event into the live state.
    pub fn apply(&mut self, event: &Event) {
        match event {
            Event::AxiomUpsert(a) => {
                if let Some(slot) = self.axioms.iter_mut().find(|x| x.id == a.id) {
                    *slot = *a;
                } else {
                    self.axioms.push(*a);
                }
            }
            Event::CorrectionSet {
                element,
                key,
                factor,
            } => {
                self.corrections.set(*element, *key, *factor);
            }
            Event::HypothesisAdd(h) => {
                if !self.hypotheses.iter().any(|x| x.id == h.id) {
                    self.hypotheses.push(*h);
                }
            }
            Event::HypothesisVerify { id, status } => {
                self.verifications.push((*id, *status));
            }
            Event::ExperimentRecord(d) => {
                self.experiments.push(*d);
            }
        }
    }

    /// Rebuild live state from an ordered event stream (replay).
    pub fn replay(events: &[Event]) -> Self {
        let mut g = Hypergraph::new();
        for e in events {
            g.apply(e);
        }
        g
    }

    /// Predict a manifest for a lattice, folding in current correction axioms.
    pub fn predict(&self, g: &LatticeGraph) -> PhysicalManifest {
        let base = g.predict_manifest();
        apply_corrections(&base, &g.composition, &self.corrections)
    }

    /// Hypotheses that have not yet been physically instantiated.
    pub fn uninstantiated(&self) -> std::vec::Vec<Uuid> {
        self.hypotheses
            .iter()
            .filter(|h| !self.experiments.iter().any(|d| d.hypothesis_id == h.id))
            .map(|h| h.id)
            .collect()
    }

    /// Rank gaps (uninstantiated hypotheses) by descending utility.
    pub fn identify_gaps(&self) -> std::vec::Vec<Gap> {
        let mut gaps: std::vec::Vec<Gap> = self
            .hypotheses
            .iter()
            .map(|h| {
                let instantiated = self.experiments.iter().any(|d| d.hypothesis_id == h.id);
                Gap {
                    hypothesis_id: h.id,
                    utility: manifest_utility(&h.expected_properties),
                    instantiated,
                }
            })
            .filter(|g| !g.instantiated)
            .collect();
        gaps.sort_by(|a, b| {
            b.utility
                .partial_cmp(&a.utility)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        gaps
    }

    /// Derive improvement targets from `target:<prop_label>` axioms; falls back
    /// to a default objective (improve thermal conductivity while lowering mass).
    pub fn targets(&self) -> std::vec::Vec<Target> {
        let mut out = Vec::new();
        for a in &self.axioms {
            let label = a.label.as_str_lossy();
            if let Some(rest) = label.strip_prefix(b"target:") {
                for k in PropertyKey::all() {
                    if k.label().as_bytes() == rest {
                        out.push(Target {
                            key: k,
                            desired: a.value,
                        });
                        break;
                    }
                }
            }
        }
        if out.is_empty() {
            out.push(Target {
                key: PropertyKey::ThermalConductivity,
                desired: 300.0,
            });
            out.push(Target {
                key: PropertyKey::Mass,
                desired: 1e-4,
            });
        }
        out
    }

    /// Look up a hypothesis by id.
    pub fn hypothesis(&self, id: Uuid) -> Option<&Hypothesis> {
        self.hypotheses.iter().find(|h| h.id == id)
    }
}
