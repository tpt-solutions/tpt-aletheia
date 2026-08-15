# tpt-aletheia-logos

The **formal verification kernel** of tpt-aletheia: a self-contained, dependently-typed-style
proof checker. tpt-aletheia will not attempt to build anything it cannot mathematically
guarantee will not catastrophically fail.

There is **no external SMT solver**. Verification is a bounded, rule-based proof search over a
fixed set of thermodynamic and structural rules. If no valid proof is found within the
computational budget, the hypothesis is rejected and a [`RejectionReason`] is produced and fed
back to `nous` to steer later search.

## Verification rules

| Rule | Guard |
|------|-------|
| `check_sanity` | Manifest sanity bounds (`R_SANITY`). |
| `check_thermo_energy` | Conservation of energy within budget (`R_ENERGY`). |
| `check_thermo_exothermic` | No runaway exothermic reaction (`RUNAWAY_THRESHOLD`, `R_EXOTHERMIC`). |
| `check_structural` | Finite-element-style stress proof-checking (`R_STRUCTURAL`). |
| `check_melting` | Above melting-point safety margin (`R_MELTING`). |

## Modules

| Module | Key types |
|--------|-----------|
| `kernel` | `ProofKernel`, `DEFAULT_BUDGET` |
| `rules` | individual `check_*` rules and their constants |
| `hash` | proof-hash helpers |

## `ProvablePhysicalLaw`

The trait is defined (and implemented) here so it can be implemented for the foreign
`Hypothesis` type from `tpt-aletheia-core` under Rust's orphan rules:

```rust
use tpt_aletheia_core::{BoundaryConditions, Hypothesis, VerificationStatus};
use tpt_aletheia_logos::ProvablePhysicalLaw;

let bc = BoundaryConditions::new();
let h: Hypothesis = /* ... */;
match h.verify(&bc) {
    VerificationStatus::Proven(_) => { /* safe to fabricate */ }
    VerificationStatus::Rejected(reason) => { /* feed `reason` back to nous */ }
    VerificationStatus::Unproven => { /* not yet attempted */ }
}
```

## Soundness

Property-based tests assert that *every* `Proven` hypothesis satisfies all verification rules
across a large randomized sample, and that verification is deterministic for a fixed input.

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
