//! Byte (de)serialization of [`Event`] for the persistent event log.
//!
//! Hand-rolled, allocation-light, and dependency-free — no external serde/SMT
//! stack. Encoding is stable across runs so the sled log can be replayed.

use crate::axiom::{AxiomCategory, PhysicalAxiom};
use crate::event::{Event, ExperimentalDelta};
use tpt_aletheia_core::{
    Composition, Element, FixedString, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest,
    ProofCertificate, ProofHash, PropertyKey, RejectionKind, RejectionReason, Uuid,
    VerificationStatus,
};

use alloc::vec::Vec;

fn put_u16(buf: &mut Vec<u8>, v: u16) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn put_u64(buf: &mut Vec<u8>, v: u64) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn put_u128(buf: &mut Vec<u8>, v: u128) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn put_f64(buf: &mut Vec<u8>, v: f64) {
    buf.extend_from_slice(&v.to_le_bytes());
}
fn put_str<const N: usize>(buf: &mut Vec<u8>, s: &FixedString<N>) {
    let n = s.len().min(255) as u8;
    buf.push(n);
    buf.extend_from_slice(s.as_str_lossy());
}
fn put_propkey(buf: &mut Vec<u8>, k: PropertyKey) {
    buf.push(k.as_u8());
}
fn put_element(buf: &mut Vec<u8>, e: Element) {
    buf.push(e.as_u8());
}
fn put_composition(buf: &mut Vec<u8>, c: &Composition) {
    buf.push(c.len() as u8);
    for (e, f) in c.iter() {
        buf.push(e.as_u8());
        put_f64(buf, f);
    }
}
fn put_manifest(buf: &mut Vec<u8>, m: &PhysicalManifest) {
    buf.push(m.len() as u8);
    for (k, v) in m.iter() {
        buf.push(k.as_u8());
        put_f64(buf, v);
    }
}
fn put_lattice(buf: &mut Vec<u8>, g: &LatticeGraph) {
    buf.push(g.kind.as_u8());
    put_composition(buf, &g.composition);
    put_f64(buf, g.lattice_constant);
    buf.push(g.repetitions.0);
    buf.push(g.repetitions.1);
    buf.push(g.repetitions.2);
    put_f64(buf, g.bond_order);
}
fn put_hypothesis(buf: &mut Vec<u8>, h: &Hypothesis) {
    put_u128(buf, h.id.as_u128());
    put_lattice(buf, &h.topology);
    put_manifest(buf, &h.expected_properties);
    put_u64(buf, h.proof_dependency.0);
}
fn put_status(buf: &mut Vec<u8>, s: &VerificationStatus) {
    match s {
        VerificationStatus::Unproven => buf.push(0),
        VerificationStatus::Proven(c) => {
            buf.push(1);
            put_u64(buf, c.hash.0);
            put_u64(buf, c.boundary_hash);
            put_lattice(buf, &c.accepted);
            buf.push(c.trace().len() as u8);
            for r in c.trace() {
                put_u16(buf, *r);
            }
        }
        VerificationStatus::Rejected(r) => {
            buf.push(2);
            buf.push(r.kind.as_u8());
            put_str(buf, &r.detail);
        }
    }
}
fn put_experiment(buf: &mut Vec<u8>, d: &ExperimentalDelta) {
    put_u128(buf, d.id.as_u128());
    put_u128(buf, d.hypothesis_id.as_u128());
    put_manifest(buf, &d.expected);
    put_manifest(buf, &d.measured);
    put_f64(buf, d.delta);
}

/// Encode an event into a byte vector.
pub fn encode(event: &Event) -> Vec<u8> {
    let mut buf = Vec::with_capacity(96);
    buf.push(event.tag());
    match event {
        Event::AxiomUpsert(a) => {
            put_u128(&mut buf, a.id.as_u128());
            put_str(&mut buf, &a.label);
            put_f64(&mut buf, a.value);
            put_str(&mut buf, &a.unit);
            buf.push(a.category.as_u8());
        }
        Event::CorrectionSet {
            element,
            key,
            factor,
        } => {
            put_element(&mut buf, *element);
            put_propkey(&mut buf, *key);
            put_f64(&mut buf, *factor);
        }
        Event::HypothesisAdd(h) => put_hypothesis(&mut buf, h),
        Event::HypothesisVerify { id, status } => {
            put_u128(&mut buf, id.as_u128());
            put_status(&mut buf, status);
        }
        Event::ExperimentRecord(d) => put_experiment(&mut buf, d),
    }
    buf
}

// ---- decoding ----

struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> Reader<'a> {
    fn u8(&mut self) -> Option<u8> {
        let v = *self.b.get(self.p)?;
        self.p += 1;
        Some(v)
    }
    fn u16(&mut self) -> Option<u16> {
        let s = self.b.get(self.p..self.p + 2)?;
        self.p += 2;
        Some(u16::from_le_bytes([s[0], s[1]]))
    }
    fn u64(&mut self) -> Option<u64> {
        let s = self.b.get(self.p..self.p + 8)?;
        self.p += 8;
        Some(u64::from_le_bytes(s.try_into().ok()?))
    }
    fn u128(&mut self) -> Option<u128> {
        let s = self.b.get(self.p..self.p + 16)?;
        self.p += 16;
        Some(u128::from_le_bytes(s.try_into().ok()?))
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.u64()?.to_le_bytes()))
    }
    fn str<const N: usize>(&mut self) -> Option<FixedString<N>> {
        let n = self.u8()? as usize;
        let s = self.b.get(self.p..self.p + n)?;
        self.p += n;
        Some(FixedString::from_bytes(s))
    }
    fn propkey(&mut self) -> Option<PropertyKey> {
        PropertyKey::from_u8(self.u8()?)
    }
    fn element(&mut self) -> Option<Element> {
        Element::from_u8(self.u8()?)
    }
    fn composition(&mut self) -> Option<Composition> {
        let n = self.u8()? as usize;
        let mut c = Composition::new();
        for _ in 0..n {
            let e = self.element()?;
            let f = self.f64()?;
            c.set(e, f);
        }
        Some(c)
    }
    fn manifest(&mut self) -> Option<PhysicalManifest> {
        let n = self.u8()? as usize;
        let mut m = PhysicalManifest::new();
        for _ in 0..n {
            let k = self.propkey()?;
            let v = self.f64()?;
            m.insert(k, v);
        }
        Some(m)
    }
    fn lattice(&mut self) -> Option<LatticeGraph> {
        let kind = LatticeKind::from_u8(self.u8()?)?;
        let composition = self.composition()?;
        let lattice_constant = self.f64()?;
        let r0 = self.u8()?;
        let r1 = self.u8()?;
        let r2 = self.u8()?;
        let bond_order = self.f64()?;
        Some(LatticeGraph {
            kind,
            composition,
            lattice_constant,
            repetitions: (r0, r1, r2),
            bond_order,
        })
    }
    fn hypothesis(&mut self) -> Option<Hypothesis> {
        let id = Uuid::from_u128(self.u128()?);
        let topology = self.lattice()?;
        let expected_properties = self.manifest()?;
        let proof_dependency = ProofHash(self.u64()?);
        Some(Hypothesis {
            id,
            topology,
            expected_properties,
            proof_dependency,
        })
    }
    fn status(&mut self) -> Option<VerificationStatus> {
        match self.u8()? {
            0 => Some(VerificationStatus::Unproven),
            1 => {
                let hash = ProofHash(self.u64()?);
                let boundary_hash = self.u64()?;
                let accepted = self.lattice()?;
                let tlen = self.u8()? as usize;
                let mut cert = ProofCertificate::new(hash, boundary_hash, accepted);
                for _ in 0..tlen {
                    cert.push_rule(self.u16()?);
                }
                Some(VerificationStatus::Proven(cert))
            }
            2 => {
                let kind = RejectionKind::from_u8(self.u8()?);
                let detail = self.str::<64>()?;
                Some(VerificationStatus::Rejected(RejectionReason {
                    kind,
                    detail,
                }))
            }
            _ => None,
        }
    }
    fn experiment(&mut self) -> Option<ExperimentalDelta> {
        let id = Uuid::from_u128(self.u128()?);
        let hypothesis_id = Uuid::from_u128(self.u128()?);
        let expected = self.manifest()?;
        let measured = self.manifest()?;
        let delta = self.f64()?;
        Some(ExperimentalDelta {
            id,
            hypothesis_id,
            expected,
            measured,
            delta,
        })
    }
}

/// Decode an event from its byte representation.
pub fn decode(buf: &[u8]) -> Option<Event> {
    let mut r = Reader { b: buf, p: 0 };
    let tag = r.u8()?;
    let event = match tag {
        1 => {
            let id = Uuid::from_u128(r.u128()?);
            let label = r.str::<32>()?;
            let value = r.f64()?;
            let unit = r.str::<16>()?;
            let category = AxiomCategory::from_u8(r.u8()?);
            Event::AxiomUpsert(PhysicalAxiom {
                id,
                label,
                value,
                unit,
                category,
            })
        }
        2 => {
            let element = r.element()?;
            let key = r.propkey()?;
            let factor = r.f64()?;
            Event::CorrectionSet {
                element,
                key,
                factor,
            }
        }
        3 => Event::HypothesisAdd(r.hypothesis()?),
        4 => {
            let id = Uuid::from_u128(r.u128()?);
            let status = r.status()?;
            Event::HypothesisVerify { id, status }
        }
        5 => Event::ExperimentRecord(r.experiment()?),
        _ => return None,
    };
    Some(event)
}
