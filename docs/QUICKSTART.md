# Quickstart — `tpt-aletheia`

This guide gets you from a fresh checkout to a running, auditable discovery loop
in a few minutes. It assumes a recent stable Rust toolchain (≥ `1.97`, the pinned
MSRV — see [`Cargo.toml`](../Cargo.toml)).

---

## 1. Build

```bash
cargo build --workspace
```

The default build compiles the **simulated** HAL and sensor backends, so the whole
closed loop runs without any physical hardware. The persistent `sled` event-log
store is enabled by default (`episteme` `persistent` feature).

## 2. Run the Aletheia Loop

```bash
# Default: 12 iterations, seed 0xA1E71011, epsilon 0.01, in-memory substrate.
cargo run -p tpt-aletheia-orchestrator

# Tunable via CLI (no recompile):
cargo run -p tpt-aletheia-orchestrator -- \
  --iterations 40 --seed 0xCAFE --epsilon 0.005 \
  --persistent ./aletheia_store        # persist learned corrections across runs
```

The loop proceeds: **gap → hypothesis → proof → compile → simulated execution →
telemetry → axiom rewrite**, then repeats. Each iteration that produces a
*proven* structure is fabricated once and measured.

### Useful flags

| Flag | Meaning |
|------|---------|
| `-n/--iterations` | Loop iterations. |
| `-s/--seed` | PRNG seed for `nous` (decimal or `0x` hex) — reproducibility. |
| `-e/--epsilon` | Epistemic-error threshold that triggers an axiom rewrite. |
| `-p/--persistent <path>` | Persist the substrate (and learned corrections) to a `sled` store. |
| `--report <path>` | Write a machine-readable JSON run report. |
| `--csv <path>` | Write a CSV of fabricated experiments (discovered materials). |
| `--dry-run` | Verify candidates only; no fabrication/measurement (safe CI). |
| `--replay <path>` | Rebuild the audit log from a persisted substrate instead of running. |
| `--trace-out <path>` | Export the proof trace (hashes + rule ids) for reproducibility. |
| `--calibration <path>` | Load a real sensor calibration file (sim-to-real transfer). |
| `--dashboard` | Live ASCII convergence sparkline instead of per-iteration lines. |

## 3. Reproduce & audit a run

Because the substrate is event-sourced, a run is fully reconstructable from its
seed and persisted events:

```bash
cargo run -p tpt-aletheia-orchestrator -- --persistent ./run1 --iterations 30 \
  --report run1.json --csv run1.csv --trace-out run1.trace.json
cargo run -p tpt-aletheia-orchestrator -- --replay ./run1 \
  --report run1.replay.json --trace-out run1.trace.json
# run1.json and run1.replay.json should match; the proof trace links every
# fabricated structure back to its verification.
```

## 4. Try the per-crate examples

```bash
cargo run -p tpt-aletheia-core       --example lattice_predict
cargo run -p tpt-aletheia-nous       --example generate
cargo run -p tpt-aletheia-demiurge   --example custom_hal
cargo run -p tpt-aletheia-aisthesis  --example custom_sensor
cargo run -p tpt-aletheia-episteme   --example persist -- ./aletheia_store
```

These demonstrate the extension points: candidate lattices (`core`), steering the
hypothesis engine (`nous`), a custom Hardware Abstraction Layer (`demiurge`), a
custom sensor (`aisthesis`), and substrate persistence/replay (`episteme`).

## 5. Benchmark & allocation guard

```bash
# Hot-path timing bench (prediction path, stack-allocated only):
cargo bench -p tpt-aletheia-episteme

# Allocation-free invariant for the prediction hot path:
cargo test -p tpt-aletheia-episteme --test alloc_guard
```

The `episteme` prediction path (`predict → predict_manifest → correction fold`) is
built from fixed-capacity `PropertyBag`s and must perform **no heap allocation**;
the `alloc_guard` test fails the build if that invariant regresses.

## 6. Scenario packs (boundary conditions, targets, element intrinsics)

Discovery objectives are expressed as **boundary conditions** (operational limits
the proof kernel must respect), **targets** (desired property values), and
**element intrinsics** (baseline bulk properties for the rule-of-mixtures
prediction). Canonical, human-authorable templates live in
[`scenarios/`](../scenarios) as TOML and YAML:

```bash
cat scenarios/thermal_conductivity.toml
cat scenarios/lightweight_structural.yaml
```

Each template documents how its fields map onto the running system:

- `boundary_conditions.*` → `BoundaryConditions` (see
  `tpt_aletheia_orchestrator::default_boundary_conditions`).
- `targets.*` → `PhysicalAxiom` material-property targets (see
  `seed_substrate` in the orchestrator).
- `element_intrinsics.<ELEMENT>.*` → `Element::intrinsic()` baseline values in
  `tpt-aletheia-core/src/topology.rs`.

Author a scenario, then feed it to the loop by mapping the file onto those two
seed functions (a `--scenario <path>` loader is intentionally left as a thin
wrapper over `default_boundary_conditions` / `seed_substrate`). The loop then
searches the gap between the targets and the current substrate, proves candidates,
fabricates the proven one, and reconciles against measurement.

## 7. Validate

```bash
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```
