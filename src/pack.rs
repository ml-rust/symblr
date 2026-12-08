//! JSON symbol pack loading and multi-pack [`SymbolCatalog`] (`json` feature).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Result, SymblrError};
use crate::registry::SymbolRegistry;
use crate::symbol::{SymbolCard, SymbolDiscipline};

/// Supported pack schema major version.
pub const SUPPORTED_SCHEMA_MAJOR: u32 = 1;

/// Semantic schema version declared by a [`PackManifest`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackSchemaVersion {
    /// Major schema version (must equal [`SUPPORTED_SCHEMA_MAJOR`]).
    pub major: u32,
    /// Minor schema version.
    pub minor: u32,
}

/// Metadata header for a distributable JSON symbol pack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackManifest {
    /// Reverse-DNS pack identifier (for example `"org.mlrust.symblr.pid"`).
    pub pack_id: String,
    /// Schema version of the pack payload.
    pub schema_version: PackSchemaVersion,
    /// Semantic version string of the pack data (for example `"0.1.0"`).
    pub version: String,
    /// Publisher or maintainer name.
    pub publisher: String,
    /// SPDX license identifier for the pack data (for example `"CC0-1.0"`).
    pub data_license: String,
    /// Concise summary of the pack contents.
    pub description: String,
    /// Disciplines covered by symbols in this pack.
    #[serde(default)]
    pub disciplines: Vec<SymbolDiscipline>,
}

/// Deserializable JSON symbol pack containing a [`PackManifest`] and [`SymbolCard`] entries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolPack {
    /// Pack metadata header.
    pub manifest: PackManifest,
    /// Static engineering symbols contained in the pack.
    pub symbols: Vec<SymbolCard>,
}

impl SymbolPack {
    /// Parses and validates a [`SymbolPack`] from a JSON string.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::Json`] if parsing fails, or [`SymblrError::InvalidPack`] /
    /// [`SymblrError::InvalidSymbol`] if validation fails.
    pub fn from_json_str(json: &str) -> Result<Self> {
        let pack: Self = serde_json::from_str(json)?;
        pack.validate()?;
        Ok(pack)
    }

    /// Reads, parses, and validates a [`SymbolPack`] from a JSON file on disk.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::Io`], [`SymblrError::Json`], or validation errors.
    pub fn load_json_file(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        let raw = fs::read_to_string(path_ref).map_err(|source| SymblrError::Io {
            path: path_ref.display().to_string(),
            source,
        })?;
        Self::from_json_str(&raw)
    }

    /// Serializes this [`SymbolPack`] to a pretty-printed JSON string.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::Json`] if serialization fails.
    pub fn to_json_string(&self) -> Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Validates the pack manifest, schema version, and every symbol card.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::InvalidPack`] or [`SymblrError::InvalidSymbol`] on error.
    pub fn validate(&self) -> Result<()> {
        let pack_id = self.manifest.pack_id.as_str();
        if pack_id.trim().is_empty() {
            return Err(SymblrError::InvalidPack {
                pack_id: pack_id.to_owned(),
                reason: "pack_id must not be empty".to_owned(),
            });
        }
        if self.manifest.schema_version.major != SUPPORTED_SCHEMA_MAJOR {
            return Err(SymblrError::InvalidPack {
                pack_id: pack_id.to_owned(),
                reason: format!(
                    "unsupported schema major version {} (expected {SUPPORTED_SCHEMA_MAJOR})",
                    self.manifest.schema_version.major
                ),
            });
        }
        if self.manifest.data_license.trim().is_empty() {
            return Err(SymblrError::InvalidPack {
                pack_id: pack_id.to_owned(),
                reason: "data_license must not be empty".to_owned(),
            });
        }
        if self.symbols.is_empty() {
            return Err(SymblrError::InvalidPack {
                pack_id: pack_id.to_owned(),
                reason: "pack must contain at least one symbol".to_owned(),
            });
        }

        let mut seen = std::collections::BTreeSet::new();
        for card in &self.symbols {
            card.validate()?;
            if !seen.insert(card.id.as_str()) {
                return Err(SymblrError::InvalidPack {
                    pack_id: pack_id.to_owned(),
                    reason: format!("duplicate symbol id '{}' inside pack", card.id),
                });
            }
        }
        Ok(())
    }
}

/// Multi-pack catalog backed by a deterministic [`SymbolRegistry`].
#[derive(Debug, Clone, Default)]
pub struct SymbolCatalog {
    manifests: Vec<PackManifest>,
    registry: SymbolRegistry,
}

impl SymbolCatalog {
    /// Creates an empty [`SymbolCatalog`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            manifests: Vec::new(),
            registry: SymbolRegistry::new(),
        }
    }

    /// Loads and validates one or more JSON symbol packs from disk into a new [`SymbolCatalog`].
    ///
    /// Rejects duplicate symbol identifiers across loaded packs.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError`] if any file cannot be read, parsed, or validated, or if
    /// two packs define the same [`crate::SymbolId`].
    pub fn load_packs<P: AsRef<Path>>(paths: &[P]) -> Result<Self> {
        let mut catalog = Self::new();
        for path in paths {
            let pack = SymbolPack::load_json_file(path)?;
            catalog.load_pack(pack)?;
        }
        Ok(catalog)
    }

    /// Validates and merges a single [`SymbolPack`] into this catalog.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::InvalidPack`] if the pack is invalid or contains a
    /// symbol identifier already present in the catalog.
    pub fn load_pack(&mut self, pack: SymbolPack) -> Result<()> {
        pack.validate()?;
        for card in &pack.symbols {
            if self.registry.get(&card.id).is_some() {
                return Err(SymblrError::InvalidPack {
                    pack_id: pack.manifest.pack_id,
                    reason: format!("symbol id '{}' already exists in catalog", card.id),
                });
            }
        }
        for card in pack.symbols {
            self.registry.insert(card)?;
        }
        self.manifests.push(pack.manifest);
        Ok(())
    }

    /// Returns the underlying deterministic [`SymbolRegistry`].
    #[must_use]
    pub fn registry(&self) -> &SymbolRegistry {
        &self.registry
    }

    /// Returns the manifests of all loaded packs in load order.
    #[must_use]
    pub fn manifests(&self) -> &[PackManifest] {
        &self.manifests
    }

    /// Looks up a symbol by string identifier.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&SymbolCard> {
        self.registry.get_by_str(id)
    }
}
