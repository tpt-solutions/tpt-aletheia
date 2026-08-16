# Scenario-template packs

These files are the human-authorable interface for defining a discovery
objective. Each scenario describes three things that feed the Aletheia Loop:

1. **boundary_conditions** — operational limits the `logos` proof kernel must
   respect (thermodynamic energy budget, max applicable force, ambient
   temperature). Maps onto `BoundaryConditions` via
   `tpt_aletheia_orchestrator::default_boundary_conditions`.

2. **targets** — desired property values the loop searches toward (e.g.
   `thermal_conductivity`, `tensile_strength`, `mass`). Maps onto
   `PhysicalAxiom` material-property axioms via `seed_substrate` in the
   orchestrator (axiom key `target:<property>`).

3. **element_intrinsics** — baseline bulk properties per element used by the
   rule-of-mixtures predictor. Maps onto `Element::intrinsic()` in
   `tpt-aletheia-core/src/topology.rs`.

## Authoring a scenario

- Keys use the `PropertyKey::label()` spelling (see
  `tpt-aletheia-core/src/properties.rs`): `thermal_conductivity`, `density`,
  `tensile_strength`, `melting_point`, `electrical_conductivity`, `mass`,
  `energy_budget`, `max_applicable_force`, `ambient_temperature`.
- `mass` and any `target:*` value live under `targets`; `energy_budget`,
  `max_applicable_force`, and `ambient_temperature` live under `boundary_conditions`.
- `element_intrinsics` may list any subset of the ten supported elements
  (`Carbon`, `Silicon`, `Oxygen`, `Hydrogen`, `Iron`, `Aluminium`, `Titanium`,
  `Copper`, `Nitrogen`, `Boron`); unlisted elements fall back to the built-in
  `intrinsic()` baseline.

## Existing packs

| File | Objective |
|------|-----------|
| `thermal_conductivity.toml` | Maximize thermal conductivity at low mass (TOML). |
| `lightweight_structural.yaml` | Maximize tensile strength at low mass (YAML). |

## Wiring a scenario into the loop

A `--scenario <path>` loader is intentionally a thin wrapper over
`default_boundary_conditions` / `seed_substrate`: parse the file, then map
`boundary_conditions.*` onto a `BoundaryConditions`, `targets.*` onto
`PhysicalAxiom` targets, and `element_intrinsics.*` onto an override table fed to
`Element::intrinsic` (or a `CorrectionStore` seeded with the deltas). With that in
place, the loop searches the gap between targets and the current substrate, proves
candidates, fabricates the proven one, and reconciles against measurement.
