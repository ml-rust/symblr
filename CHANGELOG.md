# Changelog

All notable changes to `symblr` are documented in this file.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
`symblr` uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `packs`: expand `packs/water/pack.json` with a 15-symbol wastewater and water treatment set (screens, grit chamber, equalization basin, aeration basin, diffuser grid, scraper-bridge clarifier, sludge thickener, belt filter press, aeration blower, submersible pump, motorized penstock, chemical dosing skid, UV channel, chlorine contact tank).
- `packs`: add CC0-1.0 IEC 60617 electrical single-line diagram pack at `packs/electrical/pack.json` (`org.mlrust.symblr.electrical`) with circuit breaker, disconnector, two-winding transformer, standby generator, busbar, VSD, induction motor, and overcurrent protection relay.

## [0.1.0] - 2026-12-08

### Added

- `symblr`: initial pure-Rust static engineering vector symbol catalog with `SymbolId`, `SymbolCard`, `ViewBox`, normalized `AnchorPort`, `StandardRef` (ISO 10628, ISA-5.1, IEC 60617, ISO 1101 GD&T), and deterministic `BTreeMap`-backed `SymbolRegistry`.
- `pack`: add `json`-gated `SymbolPack` and `SymbolCatalog::load_packs` with JSON Schema Draft 2020-12 at `schemas/symblr-pack.v1.schema.json`.
- `packs`: add CC0-1.0 starter packs at `packs/pid/pack.json` and `packs/water/pack.json`.

[Unreleased]: https://github.com/ml-rust/symblr/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ml-rust/symblr/releases/tag/v0.1.0
