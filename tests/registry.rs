//! Integration tests for `symblr` symbol validation and registry queries.

use symblr::{
    AnchorPort, PortDirection, StandardRef, SvgGeometry, SymbolCard, SymbolDiscipline, SymbolId,
    SymbolRegistry, ViewBox,
};

fn sample_card(id: &str, markup: &str) -> Result<SymbolCard, symblr::SymblrError> {
    Ok(SymbolCard {
        id: SymbolId::new(id)?,
        name: "Sample Symbol".to_owned(),
        discipline: SymbolDiscipline::Pid,
        category: "valve".to_owned(),
        description: "Sample static symbol.".to_owned(),
        standards: vec![StandardRef {
            organization: "ISO".to_owned(),
            code: "ISO 10628-2".to_owned(),
            edition: Some("2012".to_owned()),
            clause: None,
        }],
        geometry: SvgGeometry {
            view_box: ViewBox::new(0.0, 0.0, 64.0, 64.0),
            markup: markup.to_owned(),
            default_stroke_width: 2.0,
        },
        ports: vec![AnchorPort {
            id: "inlet".to_owned(),
            x: 0.0,
            y: 0.5,
            nx: -1.0,
            ny: 0.0,
            direction: PortDirection::In,
            label: Some("In".to_owned()),
        }],
        tags: vec!["sample".to_owned()],
    })
}

#[test]
fn builtin_symbols_validate_and_query() -> Result<(), Box<dyn std::error::Error>> {
    let registry = SymbolRegistry::with_builtin_symbols();
    assert!(!registry.is_empty());
    registry.validate_all()?;

    let gate = registry
        .get_by_str("pid.valve.gate")
        .ok_or("missing pid.valve.gate")?;
    assert_eq!(gate.discipline, SymbolDiscipline::Pid);
    assert_eq!(gate.ports.len(), 2);

    let (vx, vy) = gate.ports[0].to_view_box_coords(gate.geometry.view_box);
    assert!((vx - 8.0).abs() < 1e-9);
    assert!((vy - 32.0).abs() < 1e-9);

    let svg = gate.to_svg();
    assert!(svg.starts_with("<svg "));
    assert!(svg.contains("viewBox=\"0 0 64 64\""));

    assert!(
        !registry
            .by_discipline(SymbolDiscipline::Electrical)
            .is_empty()
    );
    assert!(!registry.by_discipline(SymbolDiscipline::Gdt).is_empty());
    assert!(!registry.by_standard("ISO 10628").is_empty());
    assert!(!registry.by_standard("IEC 60617").is_empty());
    assert!(!registry.by_tag("gdt").is_empty());
    Ok(())
}

#[test]
fn invalid_symbol_ids_are_rejected() {
    assert!(SymbolId::new("").is_err());
    assert!(SymbolId::new("UPPER.case").is_err());
    assert!(SymbolId::new(".leading.dot").is_err());
    assert!(SymbolId::new("trailing.dot.").is_err());
    assert!(SymbolId::new("double..dot").is_err());
    assert!(SymbolId::new("space in id").is_err());
    assert!(SymbolId::new("pid.valve.gate").is_ok());
}

#[test]
fn rejects_scripts_and_scada_runtime_bindings() -> Result<(), Box<dyn std::error::Error>> {
    let forbidden_snippets = [
        "<script>alert(1)</script>",
        "<rect x=\"0\" y=\"0\" width=\"10\" height=\"10\" onclick=\"run()\"/>",
        "<circle cx=\"32\" cy=\"32\" r=\"10\" data-tag=\"PUMP_01\"/>",
        "<circle cx=\"32\" cy=\"32\" r=\"10\" data-bind=\"flow\"/>",
        "<circle cx=\"32\" cy=\"32\" r=\"10\" data-faceplate=\"valve\"/>",
    ];

    for snippet in forbidden_snippets {
        let card = sample_card("pid.test.bad", snippet)?;
        assert!(
            card.validate().is_err(),
            "expected rejection for: {snippet}"
        );
    }
    Ok(())
}

#[test]
fn rejects_out_of_bounds_ports_and_bad_viewbox() -> Result<(), Box<dyn std::error::Error>> {
    let mut bad_port = sample_card("pid.test.port", "<circle cx=\"32\" cy=\"32\" r=\"10\"/>")?;
    bad_port.ports[0].x = 1.25;
    assert!(bad_port.validate().is_err());

    let mut bad_normal = sample_card("pid.test.norm", "<circle cx=\"32\" cy=\"32\" r=\"10\"/>")?;
    bad_normal.ports[0].nx = 2.0;
    bad_normal.ports[0].ny = 0.0;
    assert!(bad_normal.validate().is_err());

    let mut bad_vb = sample_card("pid.test.vb", "<circle cx=\"32\" cy=\"32\" r=\"10\"/>")?;
    bad_vb.geometry.view_box.width = 0.0;
    assert!(bad_vb.validate().is_err());
    Ok(())
}
