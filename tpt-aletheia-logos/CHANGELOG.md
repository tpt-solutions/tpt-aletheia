# Changelog

All notable changes to `tpt-aletheia-logos` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Self-contained, dependently-typed-style formal verification kernel.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the verification kernel.
- `ProofKernel` with `DEFAULT_BUDGET` bounded proof search (no external SMT solver).
- Thermodynamic rules: `check_thermo_energy`, `check_thermo_exothermic` (with
  `RUNAWAY_THRESHOLD`, `R_ENERGY`, `R_EXOTHERMIC`).
- Structural rule `check_structural` (`R_STRUCTURAL`) via finite-element-style proof-checking.
- `check_sanity` (`R_SANITY`) and `check_melting` (`R_MELTING`) guards.
- `ProvablePhysicalLaw` trait implemented for `Hypothesis` (verify + `update_axiom`).
- Property-based soundness tests: proven ⇒ all rules hold; deterministic verification.
