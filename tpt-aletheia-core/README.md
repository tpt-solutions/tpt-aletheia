# tpt-aletheia-core

Shared, `#![no_std]`-compatible **vocabulary** for the tpt-aletheia epistemic loop.

This crate defines the common data types that flow between every other subsystem in
`tpt-aletheia`: hypotheses, proof certificates, fabrication directives, lattice topologies,
physical manifests, and the epistemic error vector. It depends only on `core` and uses
fixed-capacity, stack-allocated containers so the rest of the system can run
allocation-free on its hot path. The `std` feature (enabled by default) adds convenience APIs.

---

## Features

- `#![no_std]` core; `std` is an opt-in feature (`default = ["std"]`).
- Fixed-capacity `PropertyBag` / `PhysicalManifest` backed by `PropertyKey` lookups.
- Strong newtypes: `Uuid`, `ProofHash`, `MaterialId`, `String16`, `FixedString`.
- Deterministic, allocation-free lattice manifest prediction.

## Modules

| Module | Key types |
|--------|-----------|
| `id` | `Uuid` |
| `hypothesis` | `Hypothesis`, `ProofHash` |
| `properties` | `PhysicalManifest`, `PropertyBag`, `PropertyKey`, `BoundaryConditions` |
| `topology` | `LatticeGraph`, `LatticeKind`, `Composition`, `Element` |
| `fabrication` | `FabricationDirective`, `Axis`, `MaterialId`, `String16` |
| `verification` | `VerificationStatus`, `ProofCertificate`, `RejectionReason`, `RejectionKind`, `EpistemicErrorVector` |
| `text` | `FixedString` |

## Example

```rust
use tpt_aletheia_core::{
    Composition, Element, Hypothesis, LatticeGraph, LatticeKind, PhysicalManifest, ProofHash,
    PropertyKey, Uuid,
};

let mut c = Composition::new();
c.set(Element::Carbon, 1.0);
let lattice = LatticeGraph {
    kind: LatticeKind::Cubic,
    composition: c,
    lattice_constant: 0.5,
    repetitions: (4, 4, 4),
    bond_order: 0.8,
};

// Deterministic, allocation-free prediction of the lattice's physical manifest.
let manifest: PhysicalManifest = lattice.predict_manifest();
let conductivity = manifest.get(PropertyKey::ThermalConductivity);

let hypothesis = Hypothesis {
    id: Uuid::new(),
    topology: lattice,
    expected_properties: manifest,
    proof_dependency: ProofHash::ZERO,
};
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
