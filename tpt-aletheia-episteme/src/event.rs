//! Event-sourced representation of the knowledge substrate.
//!
//! All mutations to `episteme` are expressed as [`Event`]s. The live state is a
//! pure fold over the event log, so replaying the log reconstructs state exactly
//! (CQRS/event-sourcing). [`Event`] is `#![no_std]`-compatible (plain `Copy`
//! data); byte (de)serialization lives in `codec.rs` and requires `std`.

use crate::axiom::PhysicalAxiom;
use tpt_aletheia_core::{
    Element, Hypothesis, PhysicalManifest, PropertyKey, Uuid, VerificationStatus,
};

/// Monotonic identifier for an event in the log.
pub type EventId = u64;

/// The historical record of one physical experiment: expected (theoretical)
/// versus actual (measured) outcome.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ExperimentalDelta {
    pub id: Uuid,
    pub hypothesis_id: Uuid,
    pub expected: PhysicalManifest,
    pub measured: PhysicalManifest,
    pub delta: f64,
}

/// A single mutation of the substrate, persisted to the event log.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    AxiomUpsert(PhysicalAxiom),
    CorrectionSet {
        element: Element,
        key: PropertyKey,
        factor: f64,
    },
    HypothesisAdd(Hypothesis),
    HypothesisVerify {
        id: Uuid,
        status: VerificationStatus,
    },
    ExperimentRecord(ExperimentalDelta),
}

impl Event {
    /// A stable one-byte tag used by the codec.
    pub const fn tag(&self) -> u8 {
        match self {
            Event::AxiomUpsert(_) => 1,
            Event::CorrectionSet { .. } => 2,
            Event::HypothesisAdd(_) => 3,
            Event::HypothesisVerify { .. } => 4,
            Event::ExperimentRecord(_) => 5,
        }
    }
}
