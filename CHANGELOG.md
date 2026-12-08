# Changelog

All notable changes to `symblr` are documented in this file.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
`symblr` uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-08

### Added

- `symblr`: initial pure-Rust static engineering vector symbol catalog with `SymbolId`, `SymbolCard`, `ViewBox`, normalized `AnchorPort`, `StandardRef` (ISO 10628, ISA-5.1, IEC 60617, ISO 1101 GD&T), and deterministic `BTreeMap`-backed `SymbolRegistry`.
- `pack`: add `json`-gated `SymbolPack` and `SymbolCatalog::load_packs` with JSON Schema Draft 2020-12 at `schemas/symblr-pack.v1.schema.json`.
- `packs`: add CC0-1.0 starter packs at `packs/pid/pack.json` and `packs/water/pack.json`.

[Unreleased]: https://github.com/ml-rust/symblr/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ml-rust/symblr/releases/tag/v0.1.0
