# Changelog

All notable changes to `tpt-aletheia-orchestrator` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Orchestration binary and loop driver for the full tpt-aletheia closed loop.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the orchestrator.
- `run_loop(iterations, seed)` driving episteme → nous → logos → demiurge → aisthesis.
- `default_boundary_conditions` and `CANDIDATES_PER_ROUND`.
- `RunReport` summary (iterations, hypotheses, proven/rejected, experiments, delta, converged).
- `tpt-aletheia` binary running the simulated end-to-end loop.
- Full-loop integration test (multi-iteration axiom convergence).
