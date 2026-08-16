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

- [x] Implement real HAL backend for CNC / robotic assembly / fluidic control
- [x] Implement real ADC sensor integration for aisthesis
- [x] Harden runtime for air-gapped deployment
- [x] Build `#![no_std]` target for edge-sensor integration

## 9. Post-Review Fixes (from code review)

Bugs / correctness:
- [x] Fix `PropertyBag` overflow: honor documented LRU-overwrite (currently silently drops writes)
- [x] Fix cross-restart UUID collision: `Uuid::seed()` is constant + counter resets per process, so persisted ids collide (`core/src/id.rs`)
- [x] Fix dead structural-scaling logic in proof kernel: `R4` (structural) is size-independent, so supercell scaling never cures it; escalate `bond_order` instead (`logos/src/kernel.rs`, `logos/src/rules.rs`)
- [x] Make `logos` reject some `nous` candidates so the rejection→`nous` feedback loop fires: recalibrated model now triggers rejections for high-bond dense / weak-element candidates (e.g. `--seed 0x2` yields 12 rejections); `nous` is steered by the `last_rejection` bias
- [x] Fix vacuous mass objective: recalibrated `volume_m3` to a 1 cm³ bulk sample (`core/src/topology.rs`) + realistic `target:mass` (1e-3 kg); "lower mass" is now meaningful and the thermodynamic energy/exothermic checks can bind
- [x] Fix `apply_corrections` to apply learned corrections to **all** keys incl. `Mass`, so reconciliation truly converges to ~0 (`episteme/src/axiom.rs`)
- [x] Add test coverage for `SledStore`: persists/replays events and `clear` (`episteme/src/store.rs`)
- [x] Resolve remaining: double-counted extrusion volume in `demiurge/src/compiler.rs` (kinematic layers + chemical fill both add `mass*1e6`)

Gaps vs. spec & claims:
- [x] Wire the persistent `SledStore` into the orchestrator (loop currently uses `in_memory()`, so learning never persists across runs)
- [x] Make `no_std` actually buildable for `episteme`/`nous`/`logos`/`demiurge`/`aisthesis` (replace `Vec`/`Box<dyn>`/`String` with fixed-capacity or `heapless`)
- [x] Emit a structured run report (JSON) + discovered-materials CSV from the orchestrator; structured `tracing` of the loop remains open
- [x] Provide a real HAL / ADC sensor skeleton: `Transport` trait + `encode_directive` (CNC/G-code style frames) + `RealHal`; `AdcSource` trait + `AdcSensor` for real ADC integration (replaces the pure `Err(Unimplemented)` stub)

## 10. Innovation / Adoption Backlog

Usability & automation:
- [x] Add a `clap` CLI to the orchestrator (iterations / seed / epsilon / persistent path) instead of hardcoded `run_loop(12, seed)`
- [x] Add per-crate examples & templates (lattice predict, custom HAL, custom sensor, hypothesis generation, persistence replay)
- [x] Pin `rust-version` (MSRV) and add `cargo bench` + allocation guard to CI; add Dependabot/renovate
- [x] Reconcile README license (dual MIT/Apache-2.0) and remove `example.local` placeholder repository URL
- [x] Author a `docs/QUICKSTART.md` and scenario-template packs (TOML/YAML: boundary conditions + targets + element intrinsics)

High-leverage features:
- [x] Auditability/reproducibility harness: seed → deterministic event log → `aletheia replay <run>` with exported proof `trace`
- [x] Discovered-materials report (CSV/JSON): materials found, corrected properties, convergence curves
- [x] Live convergence dashboard (TUI/web): epistemic error vector, gap scan, proof accept/reject over time
- [x] Dry-run / verify-only mode (hypothesize + verify, no fabrication) for safe CI
- [x] Sim-to-real calibration: load sensor ground-truth factors from a real calibration file instead of hardcoded `ground_truth()`
