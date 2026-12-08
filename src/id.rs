//! Canonical symbol identifiers.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize};

use crate::error::{Result, SymblrError};

/// Maximum byte length of a [`SymbolId`].
pub const MAX_SYMBOL_ID_LEN: usize = 128;

/// Validated, deterministic symbol identifier.
///
/// Canonical identifiers use lowercase ASCII letters, digits, dots, underscores,
/// and hyphens (for example `pid.valve.gate` or `iec.resistor`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct SymbolId(String);

impl SymbolId {
    /// Creates a validated [`SymbolId`].
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::InvalidId`] if the input is empty, exceeds
    /// [`MAX_SYMBOL_ID_LEN`], contains disallowed characters, starts or ends
    /// with a dot, or contains consecutive dots (`..`).
    pub fn new(raw: impl Into<String>) -> Result<Self> {
        let s = raw.into();
        validate_id(&s)?;
        Ok(Self(s))
    }

    /// Returns the identifier as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Crate-internal constructor for built-in static symbol definitions.
    ///
    /// Built-in symbols are checked by `SymbolRegistry::validate_all` in tests.
    pub(crate) fn from_static(raw: &'static str) -> Self {
        Self(raw.to_owned())
    }
}

impl AsRef<str> for SymbolId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for SymbolId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<&str> for SymbolId {
    type Error = SymblrError;

    fn try_from(value: &str) -> Result<Self> {
        Self::new(value)
    }
}

impl TryFrom<String> for SymbolId {
    type Error = SymblrError;

    fn try_from(value: String) -> Result<Self> {
        Self::new(value)
    }
}

impl<'de> Deserialize<'de> for SymbolId {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::new(raw).map_err(serde::de::Error::custom)
    }
}

/// Validates raw identifier text against canonical `SymbolId` rules.
pub(crate) fn validate_id(s: &str) -> Result<()> {
    if s.is_empty() {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: "identifier must not be empty".to_owned(),
        });
    }
    if s.len() > MAX_SYMBOL_ID_LEN {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: format!("identifier exceeds {MAX_SYMBOL_ID_LEN} bytes"),
        });
    }
    if s.starts_with('.') || s.ends_with('.') || s.contains("..") {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: "identifier must not start/end with '.' or contain '..'".to_owned(),
        });
    }
    let Some(first) = s.bytes().next() else {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: "identifier must not be empty".to_owned(),
        });
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: "identifier must start with a lowercase ASCII letter or digit".to_owned(),
        });
    }
    if !s
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(SymblrError::InvalidId {
            id: s.to_owned(),
            reason: "identifier may contain only lowercase ASCII letters, digits, '.', '_', '-'"
                .to_owned(),
        });
    }
    Ok(())
}
