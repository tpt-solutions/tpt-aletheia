# Changelog

All notable changes to `tpt-aletheia-aisthesis` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Telemetry ingestion and epistemic reconciliation layer.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the telemetry/reconciliation crate.
- `Sensor` trait with `SimulatedSensor` backend and `SensorKind` catalogue.
- `error_vector` computation (theoretical vs measured `PhysicalManifest` delta).
- `reconcile` with epsilon-threshold axiom rewriting back into `episteme`.
- `poll` high-frequency measurement loop helper and `DEFAULT_EPSILON`.
- Tests for sensor scaling and axiom convergence over repeated reconciliation.
