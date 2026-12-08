//! Pure-Rust static engineering vector symbol catalog and metadata library.
//!
//! `symblr` provides:
//! - Validated canonical [`SymbolId`] identifiers.
//! - Static [`SymbolCard`] definitions carrying SVG [`ViewBox`] and inner geometry,
//!   normalized `[0.0, 1.0]` [`AnchorPort`] coordinates with outward normals, and
//!   structured [`StandardRef`] citations (ISO 10628, ISA-5.1, IEC 60617, ISO 1101 GD&T).
//! - Deterministic `BTreeMap`-backed [`SymbolRegistry`] with built-in starter symbols.
//! - Optional `json` feature for schema-validated [`SymbolPack`] and [`SymbolCatalog`]
//!   loading (`schemas/symblr-pack.v1.schema.json`).
//!
//! ## Scope Boundary
//!
//! `symblr` is strictly static geometry and metadata. It contains no runtime state,
//! no SCADA `data-tag` / `data-bind` / `data-faceplate` bindings, and no GPU or UI
//! dependencies.
//!
//! # Examples
//!
//! ```
//! use symblr::{SymbolDiscipline, SymbolRegistry};
//!
//! let registry = SymbolRegistry::with_builtin_symbols();
//! let valve = registry
//!     .get_by_str("pid.valve.gate")
//!     .ok_or("missing pid.valve.gate symbol")?;
//!
//! assert_eq!(valve.discipline, SymbolDiscipline::Pid);
//! assert_eq!(valve.ports.len(), 2);
//! assert!(valve.to_svg().starts_with("<svg "));
//! Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod error;
pub mod id;
#[cfg(feature = "json")]
pub mod pack;
pub mod registry;
pub mod symbol;

pub use error::{Result, SymblrError};
pub use id::{MAX_SYMBOL_ID_LEN, SymbolId};
#[cfg(feature = "json")]
pub use pack::{
    PackManifest, PackSchemaVersion, SUPPORTED_SCHEMA_MAJOR, SymbolCatalog, SymbolPack,
};
pub use registry::SymbolRegistry;
pub use symbol::{
    AnchorPort, PortDirection, StandardRef, SvgGeometry, SymbolCard, SymbolDiscipline, ViewBox,
};
