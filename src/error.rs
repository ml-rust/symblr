//! Error types returned by `symblr`.

use thiserror::Error;

/// Result alias for `symblr` operations.
pub type Result<T> = std::result::Result<T, SymblrError>;

/// Errors produced when validating symbols, identifiers, registries, or packs.
#[derive(Debug, Error)]
pub enum SymblrError {
    /// A symbol identifier violates canonical naming rules.
    #[error("invalid symbol id '{id}': {reason}")]
    InvalidId {
        /// The rejected identifier text.
        id: String,
        /// Explanation of the rule violation.
        reason: String,
    },

    /// A symbol card failed static geometry, port, or metadata validation.
    #[error("invalid symbol '{id}': {reason}")]
    InvalidSymbol {
        /// Identifier of the invalid symbol.
        id: String,
        /// Explanation of the validation error.
        reason: String,
    },

    /// A symbol pack failed manifest, schema, or duplicate-ID validation.
    #[error("invalid pack '{pack_id}': {reason}")]
    InvalidPack {
        /// Identifier of the invalid pack.
        pack_id: String,
        /// Explanation of the pack error.
        reason: String,
    },

    /// Filesystem I/O error while reading a pack file.
    #[cfg(feature = "json")]
    #[error("io error reading '{path}': {source}")]
    Io {
        /// Path that failed to open or read.
        path: String,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// JSON parse or serialization error.
    #[cfg(feature = "json")]
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}
