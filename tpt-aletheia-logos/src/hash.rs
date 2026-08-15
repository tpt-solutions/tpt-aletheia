//! Hashing utilities for the proof kernel.

use tpt_aletheia_core::{BoundaryConditions, Hypothesis, ProofHash};

/// FNV-1a 64-bit hash over the bytes of a hypothesis + boundary conditions.
/// Deterministic and dependency-free; used to content-address proofs.
pub fn hash_hypothesis_bc(h: &Hypothesis, bc: &BoundaryConditions) -> ProofHash {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes.iter() {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    feed(&h.id.as_u128().to_le_bytes());
    let g = &h.topology;
    feed(&[g.kind.as_u8()]);
    for (e, f) in g.composition.iter() {
        feed(&[e.as_u8()]);
        feed(&f.to_le_bytes());
    }
    feed(&g.lattice_constant.to_le_bytes());
    feed(&[g.repetitions.0, g.repetitions.1, g.repetitions.2]);
    feed(&g.bond_order.to_le_bytes());
    for (k, v) in h.expected_properties.iter() {
        feed(&[k.as_u8()]);
        feed(&v.to_le_bytes());
    }
    feed(&hash_bc(bc).to_le_bytes());
    ProofHash(hash)
}

/// Hash boundary conditions to a 64-bit seed (used as the certificate's
/// `boundary_hash`).
pub fn hash_bc(bc: &BoundaryConditions) -> u64 {
    let mut h: u128 = 0;
    for (k, v) in bc.iter() {
        h ^= (k.as_u8() as u128) << 56;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        h ^= v.to_bits() as u128;
    }
    (h ^ (h >> 64)) as u64
}
