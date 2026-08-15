# tpt-aletheia-episteme

The **knowledge substrate** of tpt-aletheia: a zero-allocation-hot-path, event-sourced
hypergraph representing the system's current understanding of physical reality.

Mutations flow through an append-only event log ([`EventStore`](src/store.rs)) and are folded
into a live [`Hypergraph`](src/graph.rs). The prediction path (`Hypergraph::predict`) uses only
stack-allocated [`PropertyBag`](https://docs.rs/tpt-aletheia-core)s, satisfying the
allocation-free hot-path requirement.

## Roles in the loop

- **Physical Axioms** — the foundational constants and laws currently believed true
  (thermodynamic limits, material tensile strengths, …).
- **Hypothesis Nodes** — proposed deviations or novel structures (e.g. a new metamaterial lattice).
- **Experimental Deltas** — the historical record of every experiment: expected outcome vs.
  measured outcome.

## Features

- `default = ["persistent"]` — enables an embedded `sled` event-log store.
- Without `persistent`, only the in-memory store is available (useful for `no_std`/ephemeral runs).

## Modules

| Module | Key types |
|--------|-----------|
| `axiom` | `PhysicalAxiom`, `AxiomCategory`, `CorrectionStore` |
| `event` | `Event`, `EventId`, `ExperimentalDelta` |
| `graph` | `Hypergraph`, `Gap`, `Target`, `manifest_utility` |
| `codec` | `encode` / `decode` (event serialization) |
| `store` | `EventStore`, `InMemoryStore`, `SledStore`, `StoreError` |

## Example

```rust
use tpt_aletheia_core::{Composition, Element, Hypothesis, LatticeGraph, LatticeKind, Uuid};
use tpt_aletheia_episteme::{in_memory, AxiomCategory, PhysicalAxiom};

let mut epi = in_memory().unwrap();

epi.add_axiom(PhysicalAxiom::new(
    Uuid::new(),
    "target:mass",
    1e-4,
    "kg",
    AxiomCategory::MaterialProperty,
)).unwrap();

let mut c = Composition::new();
c.set(Element::Carbon, 1.0);
let lattice = LatticeGraph {
    kind: LatticeKind::Cubic,
    composition: c,
    lattice_constant: 0.5,
    repetitions: (4, 4, 4),
    bond_order: 0.8,
};
let hypothesis = Hypothesis {
    id: Uuid::new(),
    topology: lattice.clone(),
    expected_properties: lattice.predict_manifest(),
    proof_dependency: tpt_aletheia_core::ProofHash::ZERO,
};
epi.add_hypothesis(hypothesis).unwrap();

// Scan for uninstantiated, high-utility gaps that `nous` should target.
let gaps = epi.identify_gaps();
assert!(!gaps.is_empty());
```

Open a persistent substrate instead:

```rust,no_run
let epi = tpt_aletheia_episteme::open_persistent("./episteme.db").unwrap();
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
