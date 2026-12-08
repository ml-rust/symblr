# AGENTS.md

Repository instructions for `symblr`.

## Domain Boundary

`symblr` is a pure-Rust (`#![forbid(unsafe_code)]`) static engineering vector symbol catalog and metadata library.

- In scope: `SymbolId`, `SymbolCard`, static SVG geometry and `ViewBox`, normalized `AnchorPort` coordinates, engineering standard references (ISO 10628, ISA-5.1, IEC 60617, ISO 1101 / ASME Y14.5 GD&T), `BTreeMap`-backed `SymbolRegistry`, optional `json` feature for `SymbolPack` / `SymbolCatalog::load_packs`, JSON Schema (`schemas/symblr-pack.v1.schema.json`), and CC0-1.0 data packs (`packs/`).
- Out of scope: SCADA `data-tag` / `data-bind` / `data-faceplate` bindings, live telemetry or runtime state, interactive DOM/script handlers, and GPU or UI framework dependencies.

## Build and Verification

Put build artifacts under `/mnt/tmp/symblr-target`:

```bash
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo fmt --all -- --check
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo clippy --all-targets --no-default-features -- -D warnings
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo clippy --all-targets --all-features -- -D warnings
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo nextest run --no-default-features
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo nextest run --all-features
CARGO_TARGET_DIR=/mnt/tmp/symblr-target cargo test --doc --all-features
```

## Coding Rules

- Keep `src/lib.rs` wiring-only (crate docs, `pub mod`, and `pub use` re-exports).
- Keep dependencies minimal: `serde`, `thiserror`, and optional `serde_json`.
- Clippy denies `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, and `unreachable` across all targets including tests.
- All public items require doc comments (`missing_docs = "warn"`, treated as error in CI `RUSTDOCFLAGS=-D warnings`).
- Validate SVG markup against scripts and runtime binding attributes (`data-tag`, `data-bind`, `data-faceplate`).
