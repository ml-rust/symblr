//! Deterministic `BTreeMap`-backed engineering symbol registry.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::id::SymbolId;
use crate::symbol::{
    AnchorPort, PortDirection, StandardRef, SvgGeometry, SymbolCard, SymbolDiscipline, ViewBox,
};

/// Deterministic, ordered registry of static [`SymbolCard`] entries.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SymbolRegistry {
    symbols: BTreeMap<SymbolId, SymbolCard>,
}

impl SymbolRegistry {
    /// Creates an empty [`SymbolRegistry`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            symbols: BTreeMap::new(),
        }
    }

    /// Creates a [`SymbolRegistry`] populated with built-in starter engineering symbols
    /// across P&ID (ISO 10628-2 / ISA-5.1), water, electrical (IEC 60617), and GD&T (ISO 1101).
    #[must_use]
    pub fn with_builtin_symbols() -> Self {
        let mut registry = Self::new();
        for card in builtin_symbols() {
            registry.symbols.insert(card.id.clone(), card);
        }
        registry
    }

    /// Validates and inserts a [`SymbolCard`], returning any previous entry with the same ID.
    ///
    /// # Errors
    ///
    /// Returns [`crate::SymblrError`] if the card fails [`SymbolCard::validate`].
    pub fn insert(&mut self, card: SymbolCard) -> Result<Option<SymbolCard>> {
        card.validate()?;
        Ok(self.symbols.insert(card.id.clone(), card))
    }

    /// Looks up a symbol by typed [`SymbolId`].
    #[must_use]
    pub fn get(&self, id: &SymbolId) -> Option<&SymbolCard> {
        self.symbols.get(id)
    }

    /// Looks up a symbol by string identifier without allocating a validated error on miss.
    #[must_use]
    pub fn get_by_str(&self, id: &str) -> Option<&SymbolCard> {
        SymbolId::new(id)
            .ok()
            .and_then(|key| self.symbols.get(&key))
    }

    /// Returns the number of symbols in the registry.
    #[must_use]
    pub fn len(&self) -> usize {
        self.symbols.len()
    }

    /// Returns `true` if the registry contains no symbols.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.symbols.is_empty()
    }

    /// Iterates over all `(SymbolId, SymbolCard)` entries in deterministic sorted order.
    pub fn iter(&self) -> impl Iterator<Item = (&SymbolId, &SymbolCard)> {
        self.symbols.iter()
    }

    /// Returns all symbols matching a given [`SymbolDiscipline`] in sorted ID order.
    #[must_use]
    pub fn by_discipline(&self, discipline: SymbolDiscipline) -> Vec<&SymbolCard> {
        self.symbols
            .values()
            .filter(|card| card.discipline == discipline)
            .collect()
    }

    /// Returns all symbols referencing a standard whose code starts with `code_prefix`
    /// (case-insensitive, for example `"ISO 10628"` or `"IEC 60617"`).
    #[must_use]
    pub fn by_standard(&self, code_prefix: &str) -> Vec<&SymbolCard> {
        let prefix = code_prefix.to_ascii_lowercase();
        self.symbols
            .values()
            .filter(|card| {
                card.standards
                    .iter()
                    .any(|s| s.code.to_ascii_lowercase().starts_with(&prefix))
            })
            .collect()
    }

    /// Returns all symbols containing `tag` (case-insensitive) in sorted ID order.
    #[must_use]
    pub fn by_tag(&self, tag: &str) -> Vec<&SymbolCard> {
        let needle = tag.to_ascii_lowercase();
        self.symbols
            .values()
            .filter(|card| card.tags.iter().any(|t| t.eq_ignore_ascii_case(&needle)))
            .collect()
    }

    /// Validates every symbol stored in the registry.
    ///
    /// # Errors
    ///
    /// Returns the first validation error encountered.
    pub fn validate_all(&self) -> Result<()> {
        for card in self.symbols.values() {
            card.validate()?;
        }
        Ok(())
    }
}

fn port(
    id: &str,
    x: f64,
    y: f64,
    nx: f64,
    ny: f64,
    direction: PortDirection,
    label: Option<&str>,
) -> AnchorPort {
    AnchorPort {
        id: id.to_owned(),
        x,
        y,
        nx,
        ny,
        direction,
        label: label.map(str::to_owned),
    }
}

fn std_ref(org: &str, code: &str, edition: Option<&str>, clause: Option<&str>) -> StandardRef {
    StandardRef {
        organization: org.to_owned(),
        code: code.to_owned(),
        edition: edition.map(str::to_owned),
        clause: clause.map(str::to_owned),
    }
}

fn builtin_symbols() -> Vec<SymbolCard> {
    vec![
        SymbolCard {
            id: SymbolId::from_static("pid.valve.gate"),
            name: "Gate Valve".to_owned(),
            discipline: SymbolDiscipline::Pid,
            category: "valve".to_owned(),
            description: "Two-way isolation gate valve.".to_owned(),
            standards: vec![std_ref("ISO", "ISO 10628-2", Some("2012"), Some("2101"))],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 64.0, 64.0),
                markup: "<polygon points=\"8,18 32,32 8,46\"/><polygon points=\"56,18 32,32 56,46\"/><line x1=\"32\" y1=\"32\" x2=\"32\" y2=\"12\"/><line x1=\"22\" y1=\"12\" x2=\"42\" y2=\"12\"/>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: vec![
                port("inlet", 0.125, 0.5, -1.0, 0.0, PortDirection::Bidirectional, Some("In")),
                port("outlet", 0.875, 0.5, 1.0, 0.0, PortDirection::Bidirectional, Some("Out")),
            ],
            tags: vec!["valve".to_owned(), "isolation".to_owned(), "pid".to_owned()],
        },
        SymbolCard {
            id: SymbolId::from_static("pid.pump.centrifugal"),
            name: "Centrifugal Pump".to_owned(),
            discipline: SymbolDiscipline::Pid,
            category: "pump".to_owned(),
            description: "Rotodynamic centrifugal pump with tangential discharge.".to_owned(),
            standards: vec![std_ref("ISO", "ISO 10628-2", Some("2012"), Some("2301"))],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 64.0, 64.0),
                markup: "<circle cx=\"32\" cy=\"36\" r=\"18\"/><line x1=\"6\" y1=\"36\" x2=\"14\" y2=\"36\"/><line x1=\"32\" y1=\"18\" x2=\"56\" y2=\"18\"/><polygon points=\"26,28 42,36 26,44\"/>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: vec![
                port("suction", 0.09375, 0.5625, -1.0, 0.0, PortDirection::In, Some("Suction")),
                port("discharge", 0.875, 0.28125, 1.0, 0.0, PortDirection::Out, Some("Discharge")),
            ],
            tags: vec!["pump".to_owned(), "centrifugal".to_owned(), "pid".to_owned()],
        },
        SymbolCard {
            id: SymbolId::from_static("pid.instrument.flow_transmitter"),
            name: "Flow Transmitter (FT)".to_owned(),
            discipline: SymbolDiscipline::Pid,
            category: "instrument".to_owned(),
            description: "Field-mounted discrete flow transmitter bubble.".to_owned(),
            standards: vec![std_ref("ISA", "ISA-5.1", Some("2024"), Some("Table 5.1.1"))],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 64.0, 64.0),
                markup: "<circle cx=\"32\" cy=\"32\" r=\"20\"/><text x=\"32\" y=\"37\" text-anchor=\"middle\" font-size=\"16\" stroke=\"none\" fill=\"currentColor\">FT</text>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: vec![
                port("process", 0.5, 0.8125, 0.0, 1.0, PortDirection::In, Some("Process")),
                port("signal", 0.5, 0.1875, 0.0, -1.0, PortDirection::Signal, Some("Signal")),
            ],
            tags: vec!["instrument".to_owned(), "flow".to_owned(), "isa-5.1".to_owned()],
        },
        SymbolCard {
            id: SymbolId::from_static("water.tank.storage"),
            name: "Atmospheric Storage Tank".to_owned(),
            discipline: SymbolDiscipline::Water,
            category: "tank".to_owned(),
            description: "Flat-bottom atmospheric water storage tank with vented roof.".to_owned(),
            standards: vec![std_ref("ISO", "ISO 10628-2", Some("2012"), Some("1101"))],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 64.0, 64.0),
                markup: "<path d=\"M12 20 L32 10 L52 20 L52 54 L12 54 Z\"/><line x1=\"16\" y1=\"34\" x2=\"48\" y2=\"34\"/>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: vec![
                port("inlet", 0.1875, 0.375, -1.0, 0.0, PortDirection::In, Some("Inlet")),
                port("outlet", 0.8125, 0.75, 1.0, 0.0, PortDirection::Out, Some("Outlet")),
            ],
            tags: vec!["water".to_owned(), "tank".to_owned(), "storage".to_owned()],
        },
        SymbolCard {
            id: SymbolId::from_static("iec.passive.resistor"),
            name: "Fixed Resistor".to_owned(),
            discipline: SymbolDiscipline::Electrical,
            category: "passive".to_owned(),
            description: "IEC rectangular fixed resistor symbol.".to_owned(),
            standards: vec![std_ref("IEC", "IEC 60617", Some("2012"), Some("S00555"))],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 64.0, 32.0),
                markup: "<line x1=\"4\" y1=\"16\" x2=\"16\" y2=\"16\"/><rect x=\"16\" y=\"8\" width=\"32\" height=\"16\"/><line x1=\"48\" y1=\"16\" x2=\"60\" y2=\"16\"/>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: vec![
                port("a", 0.0625, 0.5, -1.0, 0.0, PortDirection::Bidirectional, Some("1")),
                port("b", 0.9375, 0.5, 1.0, 0.0, PortDirection::Bidirectional, Some("2")),
            ],
            tags: vec!["electrical".to_owned(), "resistor".to_owned(), "iec-60617".to_owned()],
        },
        SymbolCard {
            id: SymbolId::from_static("gdt.form.flatness"),
            name: "Flatness".to_owned(),
            discipline: SymbolDiscipline::Gdt,
            category: "form".to_owned(),
            description: "Geometric tolerance symbol for surface flatness.".to_owned(),
            standards: vec![
                std_ref("ISO", "ISO 1101", Some("2017"), Some("Table 1")),
                std_ref("ASME", "ASME Y14.5", Some("2018"), Some("Fig. 3-1")),
            ],
            geometry: SvgGeometry {
                view_box: ViewBox::new(0.0, 0.0, 32.0, 32.0),
                markup: "<polygon points=\"8,24 14,8 26,8 20,24\"/>".to_owned(),
                default_stroke_width: 2.0,
            },
            ports: Vec::new(),
            tags: vec!["gdt".to_owned(), "form".to_owned(), "flatness".to_owned()],
        },
    ]
}
