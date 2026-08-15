# Changelog

All notable changes to `tpt-aletheia-episteme` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Zero-allocation-hot-path event-sourced knowledge substrate.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the epistemic substrate.
- `Episteme<S>` facade over an `EventStore` + live `Hypergraph`.
- Event-sourced mutation API: `add_axiom`, `set_correction`, `add_hypothesis`,
  `record_verification`, `record_experiment`, `predict`, `identify_gaps`, `targets`.
- `Hypergraph` with stack-allocated prediction path (allocation-free hot path).
- `PhysicalAxiom`, `AxiomCategory`, `CorrectionStore` axiom model.
- `Event` / `ExperimentalDelta` event model with `codec` encode/decode.
- `InMemoryStore` and `SledStore` (`persistent` feature) backends.
