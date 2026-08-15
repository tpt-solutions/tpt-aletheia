# tpt-aletheia-orchestrator

The **loop driver** for tpt-aletheia. It wires the five subsystems into a single continuous,
closed loop and provides the `tpt-aletheia` binary that runs one full simulated iteration set.

```
episteme → nous → logos → demiurge → aisthesis → (back to episteme)
```

## Library API

- `run_loop(iterations, seed) -> Result<RunReport, StoreError>` — runs the closed loop against
  the **simulated** HAL and sensor backends, returning a summary.
- `default_boundary_conditions() -> BoundaryConditions` — the operational bounds fed to the
  proof kernel (energy budget, max force, ambient temperature).
- `CANDIDATES_PER_ROUND` — hypotheses generated per iteration (default `12`).
- `RunReport` — `iterations`, `hypotheses_generated`, `proven`, `rejected`, `experiments`,
  `final_delta`, `converged`.

## Binary

The packaged binary is named **`tpt-aletheia`**. Run the full simulated loop with:

```bash
cargo run -p tpt-aletheia-orchestrator
# or, after installing:
tpt-aletheia
```

It prints an iteration report: hypotheses generated, proofs accepted/rejected, experiments run,
final epistemic delta, and whether the model converged.

## Example (library)

```rust
use tpt_aletheia_orchestrator::run_loop;

let report = run_loop(12, 0xA1E7_1011).unwrap();
println!("proven={} rejected={} converged={}", report.proven, report.rejected, report.converged);
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
