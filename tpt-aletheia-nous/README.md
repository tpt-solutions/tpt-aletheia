# tpt-aletheia-nous

The **hypothesis engine** of tpt-aletheia — the generative core. Instead of relying on external
LLMs, `nous` uses only internal symbolic regression, evolutionary topology search, and
constrained random-walk algorithms.

It scans `episteme` for **epistemic gaps** — areas where the mathematical model predicts high
utility but lacks physical instantiation — and generates candidate atomic lattices, chemical
compositions, or structural geometries designed to exploit them. Later searches are steered
away from previous [`RejectionReason`]s delivered by `logos`.

## Algorithm pipeline

1. **Gap scan** — `scan_gaps` pulls high-utility, uninstantiated gaps from the substrate.
2. **Symbolic regression** — fit a base lattice toward the substrate's improvement targets.
3. **Evolutionary search** — evolve a population (`POP_SIZE` × `GENERATIONS`) toward fitness.
4. **Constrained random walk** — fill remaining slots by perturbing the best found lattice,
   optionally biased by a `logos` rejection.

## Constants

- `POP_SIZE = 24`
- `GENERATIONS = 20`

Search is **deterministic for a given seed**; Uuids differ (global counter) but topologies do not.

## Modules

| Module | Key items |
|--------|-----------|
| `rng` | `Rng` (deterministic PRNG) |
| `search` | `symbolic_regression`, `evolutionary_search`, `random_walk`, `mutate`, `fitness`, `to_hypothesis` |

## Example

```rust
use tpt_aletheia_core::Hypothesis;
use tpt_aletheia_episteme::in_memory;
use tpt_aletheia_nous::Nous;

let epi = in_memory().unwrap();
let mut nous = Nous::new(0xA1E7_1011);

// Generate up to 8 ranked candidate hypotheses (no prior rejection bias).
let candidates: Vec<Hypothesis> = nous.generate(&epi, 8, None);
```

## License

MIT. Part of the [tpt-aletheia](../README.md) workspace.
