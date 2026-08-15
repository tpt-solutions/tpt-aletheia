# Changelog

All notable changes to `tpt-aletheia-core` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Shared `no_std` vocabulary for the tpt-aletheia loop.

## [0.1.0] - 2026-08-16

### Added
- Initial release of the shared core vocabulary.
- `Uuid`, `ProofHash`, `MaterialId`, `String16`, `FixedString` newtypes.
- `Hypothesis`, `PhysicalManifest`, `PropertyBag`, `PropertyKey`, `BoundaryConditions`.
- `LatticeGraph`, `LatticeKind`, `Composition`, `Element` with `predict_manifest`.
- `FabricationDirective`, `Axis` for hardware instruction streams.
- `VerificationStatus`, `ProofCertificate`, `RejectionReason`, `RejectionKind`,
  `EpistemicErrorVector` verification primitives.
- `std` feature (enabled by default) layering convenience APIs over the `no_std` core.
