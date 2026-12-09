<div align="center">

# symblr

<h3>Static engineering vector symbols in Rust. Standards-indexed. Deterministic. Zero-UI.</h3>

<p>
Pure-Rust engineering symbol catalog with canonical SVG geometry, normalized anchor ports, and
ISO 10628, ISA-5.1, IEC 60617, and GD&amp;T metadata for CAD, P&amp;ID, and technical schematic tools.
</p>

<p>
  <a href="https://docs.rs/symblr"><strong>Docs</strong></a>
  ·
  <a href="https://crates.io/crates/symblr"><strong>Crate</strong></a>
  ·
  <a href="#symbol-packs"><strong>Packs</strong></a>
  ·
  <a href="#quick-start"><strong>Quick Start</strong></a>
  ·
  <a href="#building-from-source"><strong>Build</strong></a>
</p>

<p>
  <a href="https://discord.gg/jBhFk9kHPg">
    <img src="https://img.shields.io/discord/1453357769720594543?label=Discord&logo=discord&logoColor=white&color=5865F2" alt="Join the Discord">
  </a>
</p>

<p>
  <a href="https://github.com/ml-rust/symblr/actions/workflows/ci.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/ml-rust/symblr/ci.yml?branch=main&label=ci" alt="CI status">
  </a>
  <a href="https://crates.io/crates/symblr">
    <img src="https://img.shields.io/crates/v/symblr" alt="crates.io">
  </a>
  <a href="https://docs.rs/symblr">
    <img src="https://img.shields.io/docsrs/symblr" alt="docs.rs">
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/crates/l/symblr" alt="License">
  </a>
  <a href="https://github.com/ml-rust/symblr/stargazers">
    <img src="https://img.shields.io/github/stars/ml-rust/symblr?style=social" alt="GitHub stars">
  </a>
</p>

</div>

<p align="center">
  <img src="assets/catalog-preview.svg" alt="symblr engineering vector symbol packs preview" width="900">
</p>

`symblr` is a pure-Rust (`#![forbid(unsafe_code)]`) static catalog of engineering vector symbols and port metadata for piping and instrumentation diagrams (P&ID), electrical single-line diagrams (SLD), water/process schematics, and CAD/BIM drawings.

- **Pure static geometry**: Every `SymbolCard` stores a validated SVG `ViewBox`, static SVG primitives, and normalized `[0.0, 1.0]` `AnchorPort` coordinates with outward normals.
- **Standards-indexed and deterministic**: Symbols carry structured `StandardRef` metadata (ISO 10628, ISA-5.1, IEC 60617, ISO 1101) inside a `BTreeMap`-backed `SymbolRegistry`.
- **Zero runtime or UI coupling**: Depends only on `serde` and `thiserror` (plus optional `serde_json` under the `json` feature), with no GPU, UI, or runtime state bindings.

## Symbol Packs

Enable the `json` feature to load schema-validated CC0-1.0 packs (`schemas/symblr-pack.v1.schema.json`) with `SymbolCatalog::load_packs`:

| Pack | Path | Standards | License | Scope |
| --- | --- | --- | --- | --- |
| P&amp;ID | `packs/pid/pack.json` | ISO 10628-2, ISA-5.1 | CC0-1.0 | Valves, pumps, vessels, heat exchangers, and field instruments |
| Water | `packs/water/pack.json` | ISO 10628-2, ISA-5.1 | CC0-1.0 | Screens, grit chambers, equalization and aeration basins, diffuser grids, clarifiers, sludge thickeners, belt filter presses, blowers, submersible pumps, motorized penstocks, chemical dosing skids, UV channels, chlorine contact tanks, filters, and analyzers |
| Electrical | `packs/electrical/pack.json` | IEC 60617 | CC0-1.0 | Single-line diagram circuit breakers, disconnectors, two-winding transformers, standby generators, busbars, variable speed drives, induction motors, and overcurrent protection relays |

## Quick Start

Requires Rust 1.95 or newer:

```bash
cargo add symblr                  # Core catalog and built-in symbols
cargo add symblr --features json  # JSON pack loader and SymbolCatalog
```

Look up a built-in symbol, inspect its normalized anchor ports, and emit standalone static SVG:

```rust
use symblr::{SymbolDiscipline, SymbolRegistry};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SymbolRegistry::with_builtin_symbols();
    let valve = registry
        .get_by_str("pid.valve.gate")
        .ok_or("missing pid.valve.gate symbol")?;

    assert_eq!(valve.discipline, SymbolDiscipline::Pid);
    assert_eq!(valve.ports.len(), 2);

    let svg = valve.to_svg();
    assert!(svg.starts_with("<svg "));
    Ok(())
}
```

## Building from Source

```bash
cargo clippy --all-targets --no-default-features -- -D warnings
cargo clippy --all-targets --all-features -- -D warnings
cargo nextest run --no-default-features
cargo nextest run --all-features
cargo test --doc --all-features
```

## License

Apache-2.0. See [LICENSE](LICENSE). Data packs under `packs/` are dedicated under CC0-1.0.
