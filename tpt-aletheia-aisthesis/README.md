# tpt-aletheia-aisthesis

The **telemetry and reconciliation** layer of tpt-aletheia. Once `demiurge` completes
fabrication, `aisthesis` takes over: it polls sensors, computes the epistemic error vector, and
rewrites `episteme`'s correction axioms when the error exceeds an epsilon threshold — teaching
the system a new law of physics from empirical reality.

## What it does

- **Sensor ingestion** — `SimulatedSensor` (and a `Sensor` trait for real ADC integration)
  measures the fabricated structure: thermocouples, strain gauges, optical, multimeter.
- **High-frequency polling** — `poll` drives a measurement loop.
- **Epistemic error vector** — `error_vector` computes the exact delta between the proven
  theoretical `PhysicalManifest` and the measured manifest.
- **Axiom rewriting** — `reconcile` folds the error back into `episteme`'s correction axioms
  when `delta > DEFAULT_EPSILON`.

## Modules

| Module | Key items |
|--------|-----------|
| `sensor` | `Sensor`, `SensorKind`, `SimulatedSensor` |
| `reconcile` | `reconcile`, `poll`, `error_vector`, `DEFAULT_EPSILON` |

## Example

```rust
use tpt_aletheia_core::Hypothesis;
use tpt_aletheia_episteme::in_memory;
use tpt_aletheia_aisthesis::{reconcile, SimulatedSensor, DEFAULT_EPSILON};

let mut epi = in_memory().unwrap();
let hypothesis: Hypothesis = /* fabricated & measured */;
let mut sensor = SimulatedSensor::new();

let measured = sensor.measure(&hypothesis);
let ev = reconcile(&mut epi, &hypothesis, &measured, DEFAULT_EPSILON);
// If ev.delta > epsilon, the substrate's correction axioms are rewritten.
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
