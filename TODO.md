# tpt-aletheia — TODO

Tracking checklist for building the Aletheia Loop, in dependency order:
`episteme → logos → nous → demiurge → aisthesis → integration → testing → real hardware`

Scope decisions baked into this list:
- HAL is pluggable: simulated backend implemented; real hardware backend stubbed (see §8).
- `tpt-aletheia-logos` is a genuine custom-built proof kernel (no external SMT solver).
- `tpt-aletheia-nous` uses only internal symbolic regression / evolutionary search / random-walk — no external LLM calls.
- `tpt-aletheia-episteme`'s event log is backed by an embedded persistent store (sled), not memory-only.

## 0. Project Setup

- [x] Initialize Cargo workspace at repo root
- [x] Create crate `tpt-aletheia-core` for shared types (`Hypothesis`, `VerificationStatus`, `FabricationDirective`, `EpistemicErrorVector`, `ProvablePhysicalLaw`, `Uuid`/`LatticeGraph`/`PhysicalManifest`/`ProofHash` newtypes)
- [x] Create crate `tpt-aletheia-episteme`
- [x] Create crate `tpt-aletheia-logos`
- [x] Create crate `tpt-aletheia-nous`
- [x] Create crate `tpt-aletheia-demiurge`
- [x] Create crate `tpt-aletheia-aisthesis`
- [x] Create orchestration binary crate (`aletheia` or `tpt-aletheia-orchestrator`)
- [x] Configure `#![no_std]` feature flag for `tpt-aletheia-episteme`'s core path
- [x] Set up lint/format config (`rustfmt.toml`, `clippy` lints)
- [x] Set up CI (build + test + clippy on push)

## 1. tpt-aletheia-episteme (Knowledge Substrate)

- [x] Design event-sourced hypergraph data model
- [x] Integrate embedded persistent store (sled or redb) for the event log
- [x] Implement Physical Axiom representation (constants, thermodynamic limits, material properties)
- [x] Implement Hypothesis Node representation
- [x] Implement Experimental Delta log (expected vs. actual outcome per experiment)
- [x] Implement gap-identification query API (high predicted utility, low physical instantiation)
- [x] Ensure zero-allocation on the core hot path
- [x] Unit tests for hypergraph mutation, event replay, and store persistence

## 2. tpt-aletheia-logos (Formal Verification Kernel)

- [x] Design proof-term / proof-object representation
- [x] Implement core dependently-typed calculus (or practical bounded subset)
- [x] Implement thermodynamic verification rules (energy conservation, runaway-exothermic bounds)
- [x] Implement structural verification (finite-element-style stress proof-checking)
- [x] Implement bounded-time proof search with timeout
- [x] Implement `RejectionReason` generation on proof failure, fed back to nous
- [x] Implement `ProvablePhysicalLaw::verify`
- [x] Property-based tests for soundness of proof rules

## 3. tpt-aletheia-nous (Hypothesis Engine)

- [x] Implement epistemic-gap scanning against `episteme`
- [x] Implement symbolic regression engine
- [x] Implement evolutionary topology search over lattice structures
- [x] Implement constrained random-walk generator
- [x] Implement candidate generation for atomic lattices, chemical compositions, geometries
- [x] Wire consumption of `logos` rejection reasons to steer subsequent search
- [x] Unit/integration tests for candidate generation and search convergence

## 4. tpt-aletheia-demiurge (Fabrication Compiler)

- [x] Implement kinematic compilation (robotic arm trajectories, extrusion paths, assembly sequences)
- [x] Implement chemical synthesis mapping (fluidic pumping schedules, thermal cycling, valence-bonding instructions)
- [x] Implement `FabricationDirective` stream emission
- [x] Define Hardware Abstraction Layer (HAL) trait
- [x] Implement simulated HAL backend
- [x] Stub real HAL backend interface (implementation deferred, see §8)
- [x] Unit tests for compilation of representative hypotheses into directive streams

## 5. tpt-aletheia-aisthesis (Telemetry & Reconciliation)

- [x] Define sensor ingestion interface (thermocouple, strain gauge, optical, multimeter)
- [x] Implement simulated sensor backend
- [x] Implement high-frequency polling loop
- [x] Implement `EpistemicErrorVector` calculation (theoretical vs. measured manifest delta)
- [x] Implement epsilon-threshold axiom-rewriting back into `episteme`
- [x] Implement `ProvablePhysicalLaw::update_axiom`
- [x] Unit tests for error-vector calculation and axiom update triggering

## 6. Loop Integration

- [x] Wire episteme → nous → logos → demiurge → aisthesis → episteme into a single continuous loop
- [x] Implement orchestration binary driving one loop iteration
- [x] End-to-end simulated iteration test matching spec §3 (gap → hypothesis → proof → compile → simulated execution → telemetry → axiom update)
- [x] Add loop-level logging/tracing for observability during development

## 7. Testing & Validation

- [x] Unit test coverage across all five crates
- [x] Property-based tests for the proof kernel (logos)
- [x] Full-loop integration test (multi-iteration, checking axiom convergence over time)
- [x] Benchmark to validate zero-allocation claims in episteme's hot path

## 8. Future / Real Hardware

- [ ] Implement real HAL backend for CNC / robotic assembly / fluidic control
- [ ] Implement real ADC sensor integration for aisthesis
- [ ] Harden runtime for air-gapped deployment
- [ ] Build `#![no_std]` target for edge-sensor integration
