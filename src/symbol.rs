//! Static engineering symbol geometry, normalized anchor ports, and standard references.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::error::{Result, SymblrError};
use crate::id::{SymbolId, validate_id};

/// Forbidden tokens in static SVG markup to enforce pure geometry without scripts
/// or SCADA runtime bindings.
const FORBIDDEN_MARKUP_TOKENS: &[&str] = &[
    "<script",
    "javascript:",
    "data-tag",
    "data-bind",
    "data-faceplate",
];

/// Engineering discipline classification for a symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolDiscipline {
    /// Process and instrumentation diagrams (ISO 10628 / ISA-5.1).
    Pid,
    /// Water and wastewater treatment process diagrams.
    Water,
    /// Electrical and electronic schematics (IEC 60617).
    Electrical,
    /// Fluid power hydraulic schematics (ISO 1219).
    Hydraulic,
    /// Fluid power pneumatic schematics (ISO 1219).
    Pneumatic,
    /// Geometric dimensioning and tolerancing (ISO 1101 / ASME Y14.5).
    Gdt,
    /// Architectural and building systems symbols.
    Architectural,
    /// General-purpose technical drawing symbols.
    General,
}

/// Reference to an engineering drawing standard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandardRef {
    /// Issuing standards body (for example `"ISO"`, `"ISA"`, `"IEC"`, `"ASME"`).
    pub organization: String,
    /// Standard designation (for example `"ISO 10628-2"`, `"ISA-5.1"`, `"IEC 60617"`).
    pub code: String,
    /// Optional edition year or revision string (for example `"2012"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edition: Option<String>,
    /// Optional clause, table, or symbol index reference.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clause: Option<String>,
}

/// SVG coordinate system bounds (`viewBox="min_x min_y width height"`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewBox {
    /// Minimum X coordinate.
    pub min_x: f64,
    /// Minimum Y coordinate.
    pub min_y: f64,
    /// Positive width of the coordinate box.
    pub width: f64,
    /// Positive height of the coordinate box.
    pub height: f64,
}

impl ViewBox {
    /// Creates a new [`ViewBox`].
    #[must_use]
    pub const fn new(min_x: f64, min_y: f64, width: f64, height: f64) -> Self {
        Self {
            min_x,
            min_y,
            width,
            height,
        }
    }

    /// Formats the box as an SVG `viewBox` attribute string.
    #[must_use]
    pub fn to_svg_attr(&self) -> String {
        format!(
            "{} {} {} {}",
            self.min_x, self.min_y, self.width, self.height
        )
    }

    /// Validates that all coordinates are finite and dimensions are strictly positive.
    pub fn validate(&self, symbol_id: &str) -> Result<()> {
        if !self.min_x.is_finite()
            || !self.min_y.is_finite()
            || !self.width.is_finite()
            || !self.height.is_finite()
        {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "view_box coordinates must be finite".to_owned(),
            });
        }
        if self.width <= 0.0 || self.height <= 0.0 {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "view_box width and height must be positive".to_owned(),
            });
        }
        Ok(())
    }
}

/// Flow or connection direction semantics for a symbol port.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PortDirection {
    /// Process or signal inlet.
    In,
    /// Process or signal outlet.
    Out,
    /// Bidirectional connection port.
    Bidirectional,
    /// Control or actuation port.
    Control,
    /// Measurement or instrument signal port.
    Signal,
}

/// Connection anchor point in normalized `[0.0, 1.0]` viewBox coordinates.
///
/// `(x = 0.0, y = 0.0)` maps to `(view_box.min_x, view_box.min_y)` and
/// `(x = 1.0, y = 1.0)` maps to `(view_box.min_x + view_box.width, view_box.min_y + view_box.height)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnchorPort {
    /// Unique port identifier within the owning symbol (for example `"inlet"`, `"outlet"`).
    pub id: String,
    /// Normalized X position in `[0.0, 1.0]`.
    pub x: f64,
    /// Normalized Y position in `[0.0, 1.0]`.
    pub y: f64,
    /// Outward connection normal X component (`(0.0, 0.0)` for omnidirectional ports).
    pub nx: f64,
    /// Outward connection normal Y component (`(0.0, 0.0)` for omnidirectional ports).
    pub ny: f64,
    /// Semantic direction of the port.
    pub direction: PortDirection,
    /// Optional human-readable port label.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

impl AnchorPort {
    /// Maps this port's normalized position into the owning symbol's `view_box` coordinates.
    #[must_use]
    pub fn to_view_box_coords(&self, view_box: ViewBox) -> (f64, f64) {
        (
            view_box.min_x + self.x * view_box.width,
            view_box.min_y + self.y * view_box.height,
        )
    }

    /// Validates normalized coordinate bounds and outward normal vector length.
    pub fn validate(&self, symbol_id: &str) -> Result<()> {
        if self.id.trim().is_empty() {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "anchor port id must not be empty".to_owned(),
            });
        }
        if !self.x.is_finite() || !self.y.is_finite() {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: format!("port '{}' coordinates must be finite", self.id),
            });
        }
        if !(0.0..=1.0).contains(&self.x) || !(0.0..=1.0).contains(&self.y) {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: format!(
                    "port '{}' normalized coordinates ({}, {}) must lie in [0.0, 1.0]",
                    self.id, self.x, self.y
                ),
            });
        }
        if !self.nx.is_finite() || !self.ny.is_finite() {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: format!("port '{}' normal components must be finite", self.id),
            });
        }
        let norm = self.nx.hypot(self.ny);
        if norm != 0.0 && (norm - 1.0).abs() > 1e-3 {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: format!(
                    "port '{}' normal ({}, {}) must be unit-length or (0, 0)",
                    self.id, self.nx, self.ny
                ),
            });
        }
        Ok(())
    }
}

/// Static SVG vector geometry for a symbol.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SvgGeometry {
    /// Coordinate bounds of the symbol geometry.
    pub view_box: ViewBox,
    /// Static SVG inner elements (`<path>`, `<line>`, `<circle>`, `<rect>`, `<polygon>`, etc.).
    pub markup: String,
    /// Recommended stroke width in `view_box` units.
    #[serde(default = "default_stroke_width")]
    pub default_stroke_width: f64,
}

const fn default_stroke_width() -> f64 {
    2.0
}

impl SvgGeometry {
    /// Validates `view_box`, stroke width, and static-only SVG markup rules.
    pub fn validate(&self, symbol_id: &str) -> Result<()> {
        self.view_box.validate(symbol_id)?;
        if !self.default_stroke_width.is_finite() || self.default_stroke_width <= 0.0 {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "default_stroke_width must be finite and positive".to_owned(),
            });
        }
        if self.markup.trim().is_empty() {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "svg markup must not be empty".to_owned(),
            });
        }
        let lower = self.markup.to_ascii_lowercase();
        for token in FORBIDDEN_MARKUP_TOKENS {
            if lower.contains(token) {
                return Err(SymblrError::InvalidSymbol {
                    id: symbol_id.to_owned(),
                    reason: format!("svg markup contains forbidden token '{token}'"),
                });
            }
        }
        if has_inline_event_handler(&lower) {
            return Err(SymblrError::InvalidSymbol {
                id: symbol_id.to_owned(),
                reason: "svg markup must not contain inline event handler attributes".to_owned(),
            });
        }
        Ok(())
    }
}

/// Checks for inline HTML/SVG event attributes like `onclick=` or `onload=`.
fn has_inline_event_handler(lower_markup: &str) -> bool {
    let bytes = lower_markup.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        let preceded_by_ws = i == 0 || bytes[i - 1].is_ascii_whitespace();
        if preceded_by_ws && bytes[i] == b'o' && bytes[i + 1] == b'n' {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_alphabetic() {
                j += 1;
            }
            if j > i + 2 {
                let mut k = j;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < bytes.len() && bytes[k] == b'=' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Static engineering vector symbol record with metadata, geometry, and anchor ports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolCard {
    /// Canonical symbol identifier (for example `pid.valve.gate`).
    pub id: SymbolId,
    /// Human-readable symbol name.
    pub name: String,
    /// Primary engineering discipline.
    pub discipline: SymbolDiscipline,
    /// Category within the discipline (for example `"valve"`, `"pump"`, `"instrument"`).
    pub category: String,
    /// Concise static description of the symbol.
    pub description: String,
    /// Referenced engineering standards.
    #[serde(default)]
    pub standards: Vec<StandardRef>,
    /// Static SVG geometry and coordinate bounds.
    pub geometry: SvgGeometry,
    /// Normalized connection anchor ports.
    #[serde(default)]
    pub ports: Vec<AnchorPort>,
    /// Searchable lowercase tags.
    #[serde(default)]
    pub tags: Vec<String>,
}

impl SymbolCard {
    /// Validates all metadata, standard references, static SVG geometry, and anchor ports.
    ///
    /// # Errors
    ///
    /// Returns [`SymblrError::InvalidId`] or [`SymblrError::InvalidSymbol`] if any
    /// invariant is violated.
    pub fn validate(&self) -> Result<()> {
        validate_id(self.id.as_str())?;
        let id = self.id.as_str();

        if self.name.trim().is_empty() {
            return Err(SymblrError::InvalidSymbol {
                id: id.to_owned(),
                reason: "symbol name must not be empty".to_owned(),
            });
        }
        if self.category.trim().is_empty() {
            return Err(SymblrError::InvalidSymbol {
                id: id.to_owned(),
                reason: "symbol category must not be empty".to_owned(),
            });
        }
        for std_ref in &self.standards {
            if std_ref.organization.trim().is_empty() || std_ref.code.trim().is_empty() {
                return Err(SymblrError::InvalidSymbol {
                    id: id.to_owned(),
                    reason: "standard reference organization and code must not be empty".to_owned(),
                });
            }
        }

        self.geometry.validate(id)?;

        let mut seen_ports = BTreeSet::new();
        for port in &self.ports {
            port.validate(id)?;
            if !seen_ports.insert(port.id.as_str()) {
                return Err(SymblrError::InvalidSymbol {
                    id: id.to_owned(),
                    reason: format!("duplicate anchor port id '{}'", port.id),
                });
            }
        }

        Ok(())
    }

    /// Renders a standalone static `<svg>` document string for this symbol.
    #[must_use]
    pub fn to_svg(&self) -> String {
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{}\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            self.geometry.view_box.to_svg_attr(),
            self.geometry.default_stroke_width,
            self.geometry.markup
        )
    }
}
