# Changelog

All notable changes to `tpt-aletheia-demiurge` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Fabrication compiler bridging verified hypotheses to hardware via a pluggable HAL.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the fabrication compiler.
- `Compiler` with kinematic compilation and chemical-synthesis mapping.
- `FabricationDirective` stream emission (always `Halt`-terminated).
- `Hal` trait with `SimulatedHal` (working) and `RealHal` (stubbed, `HalError::Unimplemented`).
- `fabricate` helper compiling and executing on any `Hal`, returning `ExecutionReport`.
- Unit tests for directive compilation and simulated execution.
