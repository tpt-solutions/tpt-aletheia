//! `tpt-aletheia-episteme` — the zero-allocation-hot-path knowledge substrate.
//!
//! Mutations flow through an append-only event log ([`EventStore`]) and are
//! folded into a live [`Hypergraph`]. The prediction path (`Hypergraph::predict`)
//! uses only stack-allocated [`PropertyBag`]`s, satisfying the allocation-free
//! hot-path requirement.

#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod axiom;
pub mod codec;
pub mod event;
pub mod graph;
pub mod store;

pub use axiom::{AxiomCategory, CorrectionStore, PhysicalAxiom};
pub use event::{Event, EventId, ExperimentalDelta};
pub use graph::{manifest_utility, Gap, Hypergraph, Target};
pub use store::{EventStore, InMemoryStore, StoreError};
#[cfg(feature = "persistent")]
pub use store::SledStore;

use alloc::vec::Vec;
use tpt_aletheia_core::{
    Element, Hypothesis, LatticeGraph, PhysicalManifest, PropertyKey, Uuid, VerificationStatus,
};

/// The knowledge substrate: an event log plus its reconstructed live state.
pub struct Episteme<S: EventStore> {
    store: S,
    state: Hypergraph,
}

impl<S: EventStore> Episteme<S> {
    /// Construct from an existing store, replaying any persisted events.
    pub fn new(store: S) -> Result<Self, StoreError> {
        let mut state = Hypergraph::new();
        for (_, ev) in store.iter() {
            state.apply(&ev);
        }
        Ok(Episteme { store, state })
    }

    /// Number of persisted events.
    pub fn len(&self) -> u64 {
        self.store.len()
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }

    /// Borrow the live hypergraph.
    pub fn graph(&self) -> &Hypergraph {
        &self.state
    }

    fn commit(&mut self, event: Event) -> Result<EventId, StoreError> {
        let id = self.store.append(&event)?;
        self.state.apply(&event);
        Ok(id)
    }

    /// Upsert a physical axiom.
    pub fn add_axiom(&mut self, axiom: PhysicalAxiom) -> Result<EventId, StoreError> {
        self.commit(Event::AxiomUpsert(axiom))
    }

    /// Set a multiplicative correction factor for an element/property pair.
    pub fn set_correction(
        &mut self,
        element: Element,
        key: PropertyKey,
        factor: f64,
    ) -> Result<EventId, StoreError> {
        self.commit(Event::CorrectionSet {
            element,
            key,
            factor,
        })
    }

    /// Register a new hypothesis node.
    pub fn add_hypothesis(&mut self, h: Hypothesis) -> Result<EventId, StoreError> {
        self.commit(Event::HypothesisAdd(h))
    }

    /// Record the verification outcome of a hypothesis.
    pub fn record_verification(
        &mut self,
        id: Uuid,
        status: VerificationStatus,
    ) -> Result<EventId, StoreError> {
        self.commit(Event::HypothesisVerify { id, status })
    }

    /// Record the outcome of a physical experiment (expected vs. measured).
    pub fn record_experiment(&mut self, d: ExperimentalDelta) -> Result<EventId, StoreError> {
        self.commit(Event::ExperimentRecord(d))
    }

    /// Predict the manifest for a lattice, incorporating current corrections.
    pub fn predict(&self, g: &LatticeGraph) -> PhysicalManifest {
        self.state.predict(g)
    }

    /// List uninstantiated hypotheses ranked by utility (gap scan for `nous`).
    pub fn identify_gaps(&self) -> Vec<Gap> {
        self.state.identify_gaps()
    }

    /// Derive improvement targets from the axiom set.
    pub fn targets(&self) -> Vec<Target> {
        self.state.targets()
    }

    /// Reset the underlying store.
    pub fn clear(&mut self) -> Result<(), StoreError> {
        self.store.clear()?;
        self.state = Hypergraph::new();
        Ok(())
    }
}

/// Convenience constructor for an in-memory substrate (tests / ephemeral runs).
pub fn in_memory() -> Result<Episteme<InMemoryStore>, StoreError> {
    Episteme::new(InMemoryStore::new())
}

#[cfg(feature = "persistent")]
/// Open a persistent substrate backed by `sled` at `path`.
pub fn open_persistent(path: &str) -> Result<Episteme<SledStore>, StoreError> {
    Episteme::new(SledStore::open(path)?)
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use tpt_aletheia_core::{
        Composition, Element, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest, ProofHash,
        PropertyKey, Uuid,
    };

    fn carbon_lattice() -> LatticeGraph {
        let mut c = Composition::new();
        c.set(Element::Carbon, 1.0);
        LatticeGraph {
            kind: LatticeKind::Cubic,
            composition: c,
            lattice_constant: 0.5,
            repetitions: (4, 4, 4),
            bond_order: 0.8,
        }
    }

    #[test]
    fn in_memory_roundtrip_and_query() {
        let mut epi = in_memory().unwrap();
        let axiom = PhysicalAxiom::new(
            Uuid::new(),
            "target:mass",
            1e-4,
            "kg",
            AxiomCategory::MaterialProperty,
        );
        epi.add_axiom(axiom).unwrap();
        let h = Hypothesis {
            id: Uuid::new(),
            topology: carbon_lattice(),
            expected_properties: PhysicalManifest::new(),
            proof_dependency: ProofHash::ZERO,
        };
        epi.add_hypothesis(h).unwrap();
        assert_eq!(epi.len(), 2);
        assert!(!epi.identify_gaps().is_empty());
        assert!(!epi.targets().is_empty());
    }

    #[test]
    fn correction_folds_into_prediction() {
        let mut epi = in_memory().unwrap();
        let base = epi.predict(&carbon_lattice());
        let before = base.get(PropertyKey::ThermalConductivity).unwrap();
        epi.set_correction(Element::Carbon, PropertyKey::ThermalConductivity, 0.5)
            .unwrap();
        let after = epi
            .predict(&carbon_lattice())
            .get(PropertyKey::ThermalConductivity)
            .unwrap();
        assert!((after - before * 0.5).abs() < 1e-9);
    }

    #[test]
    fn event_codec_roundtrips() {
        let e = Event::CorrectionSet {
            element: Element::Silicon,
            key: PropertyKey::Density,
            factor: 1.5,
        };
        let bytes = crate::codec::encode(&e);
        let decoded = crate::codec::decode(&bytes).expect("decode");
        assert_eq!(e, decoded);
    }

    #[test]
    fn store_persists_and_replays() {
        let mut a = InMemoryStore::new();
        let e = Event::CorrectionSet {
            element: Element::Iron,
            key: PropertyKey::TensileStrength,
            factor: 2.0,
        };
        a.append(&e).unwrap();
        assert_eq!(a.len(), 1);
        let mut g = Hypergraph::new();
        for (_, ev) in a.iter() {
            g.apply(&ev);
        }
        assert_eq!(
            g.corrections
                .get(Element::Iron, PropertyKey::TensileStrength),
            2.0
        );
    }
}
