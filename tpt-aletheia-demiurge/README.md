# tpt-aletheia-demiurge

The **fabrication compiler** of tpt-aletheia — the bridge between verified mathematics and
physical matter. `demiurge` translates proven mathematical models into low-level, deterministic
hardware instructions via a pluggable Hardware Abstraction Layer (HAL).

## What it does

- **Kinematic compilation** — robotic arm trajectories, extrusion paths, assembly sequences.
- **Chemical synthesis mapping** — fluidic pumping schedules, thermal cycling, valence-bonding
  instructions.
- **Directive emission** — emits a strictly-typed `FabricationDirective` stream to the HAL,
  always terminated by a `Halt`.

## Modules

| Module | Key types |
|--------|-----------|
| `compiler` | `Compiler`, `element_material` |
| `hal` | `Hal`, `HalState`, `HalError`, `ExecutionReport`, `SimulatedHal`, `RealHal` |

## HAL

The [`Hal`] trait abstracts the physical substrate:

- `SimulatedHal` — a fully working simulated backend for the closed loop without hardware.
- `RealHal` — **stubbed**; returns `HalError::Unimplemented` (real CNC / robotic / fluidic
  integration is future work, see the workspace [`TODO.md`](../TODO.md)).

## Example

```rust
use tpt_aletheia_core::Hypothesis;
use tpt_aletheia_demiurge::{fabricate, SimulatedHal};

let hypothesis: Hypothesis = /* verified by logos */;
let mut hal = SimulatedHal::new();
let report = fabricate(&mut hal, &hypothesis).unwrap();
assert!(report.directives_executed > 0);
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
