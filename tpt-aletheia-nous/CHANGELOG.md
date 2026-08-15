# Changelog

All notable changes to `tpt-aletheia-nous` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Generative hypothesis engine (symbolic regression, evolutionary search, random walk).

## [0.1.0] - 2026-08-16

### Added
- Initial release of the hypothesis engine.
- `Nous` engine with `scan_gaps` and `generate` (gap → ranked candidates).
- Deterministic `Rng` and `search` algorithms: `symbolic_regression`,
  `evolutionary_search`, `random_walk`, `mutate`, `fitness`, `to_hypothesis`.
- Rejection-reason bias wiring from `logos` into later searches.
- `POP_SIZE` / `GENERATIONS` search tuning constants.
- Deterministic-for-seed property tests and candidate-validity tests.
