//! `tpt-aletheia-core` — shared vocabulary for the Aletheia Loop.
//!
//! This crate is `#![no_std]`-compatible and depends only on `core`. All hot-path
//! data structures are backed by fixed-capacity arrays so that the epistemic core
//! can run allocation-free. `std` is only required for convenience APIs.
//!
//! The whole stack is `unsafe_code`-free and uses no network transports, so it is
//! suitable for air-gapped / offline deployment: every dependency (e.g. the
//! embedded `sled` store) is local, and all learning is captured in the on-disk
//! event log.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]

#[cfg(feature = "std")]
extern crate std;

pub mod fabrication;
pub mod hypothesis;
pub mod id;
pub mod properties;
pub mod text;
pub mod topology;
pub mod verification;

pub use fabrication::{Axis, FabricationDirective, MaterialId, String16};
pub use hypothesis::{Hypothesis, ProofHash};
pub use id::Uuid;
pub use properties::{BoundaryConditions, PhysicalManifest, PropertyBag, PropertyKey};
pub use text::FixedString;
pub use topology::{Composition, Element, LatticeGraph, LatticeKind};
pub use verification::{
    EpistemicErrorVector, ProofCertificate, RejectionKind, RejectionReason, VerificationStatus,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuid_unique_and_roundtrips() {
        let a = Uuid::new();
        let b = Uuid::new();
        assert_ne!(a, b);
        assert_eq!(Uuid::from_u128(a.as_u128()), a);
    }

    #[test]
    fn property_bag_insert_get_overwrite() {
        let mut m = PhysicalManifest::new();
        assert!(m.is_empty());
        assert!(m.insert(PropertyKey::ThermalConductivity, 12.0));
        assert_eq!(m.get(PropertyKey::ThermalConductivity), Some(12.0));
        assert!(m.insert(PropertyKey::ThermalConductivity, 24.0));
        assert_eq!(m.get(PropertyKey::ThermalConductivity), Some(24.0));
    }

    #[test]
    fn property_bag_relative_delta() {
        let mut a = PhysicalManifest::new();
        let mut b = PhysicalManifest::new();
        a.insert(PropertyKey::ThermalConductivity, 100.0);
        b.insert(PropertyKey::ThermalConductivity, 104.0);
        // Relative delta normalizes by max(|a|,|b|): 4/104 ≈ 0.03846.
        assert!((a.relative_delta(&b) - 4.0 / 104.0).abs() < 1e-9);
    }

    #[test]
    fn lattice_predict_is_deterministic() {
        let mut c = Composition::new();
        c.set(Element::Carbon, 1.0);
        let g = LatticeGraph {
            kind: LatticeKind::Cubic,
            composition: c,
            lattice_constant: 0.5,
            repetitions: (4, 4, 4),
            bond_order: 0.8,
        };
        let m1 = g.predict_manifest();
        let m2 = g.predict_manifest();
        assert_eq!(m1.get(PropertyKey::Mass), m2.get(PropertyKey::Mass));
        assert!(m1.get(PropertyKey::Mass).unwrap() > 0.0);
    }
}
