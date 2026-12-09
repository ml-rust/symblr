//! Integration tests for JSON symbol packs and `SymbolCatalog`.

#![cfg(feature = "json")]

use std::path::PathBuf;

use symblr::{SymbolCatalog, SymbolDiscipline, SymbolPack};

fn pack_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn load_all_packs_via_catalog() -> Result<(), Box<dyn std::error::Error>> {
    let paths = [
        pack_path("packs/pid/pack.json"),
        pack_path("packs/water/pack.json"),
        pack_path("packs/electrical/pack.json"),
    ];
    let catalog = SymbolCatalog::load_packs(&paths)?;

    assert_eq!(catalog.manifests().len(), 3);
    assert_eq!(catalog.manifests()[0].pack_id, "org.mlrust.symblr.pid");
    assert_eq!(catalog.manifests()[1].pack_id, "org.mlrust.symblr.water");
    assert_eq!(
        catalog.manifests()[2].pack_id,
        "org.mlrust.symblr.electrical"
    );
    for manifest in catalog.manifests() {
        assert_eq!(manifest.data_license, "CC0-1.0");
    }

    assert_eq!(
        catalog
            .registry()
            .by_discipline(SymbolDiscipline::Pid)
            .len(),
        10
    );
    assert_eq!(
        catalog
            .registry()
            .by_discipline(SymbolDiscipline::Water)
            .len(),
        21
    );
    assert_eq!(
        catalog
            .registry()
            .by_discipline(SymbolDiscipline::Electrical)
            .len(),
        8
    );
    assert_eq!(catalog.registry().len(), 39);

    catalog.registry().validate_all()?;

    let valve = catalog
        .get("pid.valve.control")
        .ok_or("missing pid.valve.control")?;
    assert_eq!(valve.discipline, SymbolDiscipline::Pid);
    assert_eq!(valve.ports.len(), 3);

    let required_water_ids = [
        "water.screen.coarse_bar",
        "water.screen.fine_bar",
        "water.basin.grit_chamber",
        "water.basin.equalization",
        "water.basin.aeration",
        "water.aeration.diffuser_grid",
        "water.basin.clarifier",
        "water.sludge.thickener",
        "water.sludge.belt_filter_press",
        "water.blower.aeration",
        "water.pump.submersible",
        "water.gate.motorized_penstock",
        "water.skid.chemical_dosing",
        "water.disinfection.uv_channel",
        "water.disinfection.chlorine_contact",
    ];
    for id in required_water_ids {
        let card = catalog
            .get(id)
            .ok_or_else(|| format!("missing water symbol '{id}'"))?;
        assert_eq!(card.discipline, SymbolDiscipline::Water);
        assert!(!card.ports.is_empty());
        assert!(card.to_svg().starts_with("<svg "));
    }

    let required_electrical_ids = [
        "iec.switchgear.circuit_breaker",
        "iec.switchgear.disconnector",
        "iec.transformer.two_winding",
        "iec.machine.standby_generator",
        "iec.distribution.busbar",
        "iec.drive.vsd",
        "iec.machine.induction_motor",
        "iec.protection.overcurrent_relay",
    ];
    for id in required_electrical_ids {
        let card = catalog
            .get(id)
            .ok_or_else(|| format!("missing electrical symbol '{id}'"))?;
        assert_eq!(card.discipline, SymbolDiscipline::Electrical);
        assert!(!card.ports.is_empty());
        assert!(card.to_svg().starts_with("<svg "));
    }

    Ok(())
}

#[test]
fn each_pack_validates_and_roundtrips() -> Result<(), Box<dyn std::error::Error>> {
    let pack_files = [
        "packs/pid/pack.json",
        "packs/water/pack.json",
        "packs/electrical/pack.json",
    ];
    for rel in pack_files {
        let pack = SymbolPack::load_json_file(pack_path(rel))?;
        pack.validate()?;
        let serialized = pack.to_json_string()?;
        let reparsed = SymbolPack::from_json_str(&serialized)?;
        assert_eq!(pack, reparsed);
    }

    let pid_pack = SymbolPack::load_json_file(pack_path("packs/pid/pack.json"))?;
    let mut catalog = SymbolCatalog::new();
    catalog.load_pack(pid_pack.clone())?;
    assert!(catalog.load_pack(pid_pack).is_err());
    Ok(())
}

#[test]
fn rejects_forbidden_attributes_in_pack_markup() -> Result<(), Box<dyn std::error::Error>> {
    let base_pack = SymbolPack::load_json_file(pack_path("packs/electrical/pack.json"))?;
    let forbidden_snippets = [
        "<rect data-tag=\"CB-101\" x=\"0\" y=\"0\" width=\"10\" height=\"10\"/>",
        "<rect data-bind=\"state\" x=\"0\" y=\"0\" width=\"10\" height=\"10\"/>",
        "<rect data-faceplate=\"breaker\" x=\"0\" y=\"0\" width=\"10\" height=\"10\"/>",
        "<script>alert(1)</script><rect x=\"0\" y=\"0\" width=\"10\" height=\"10\"/>",
        "<a href=\"javascript:void(0)\"><rect x=\"0\" y=\"0\" width=\"10\" height=\"10\"/></a>",
        "<rect onclick=\"toggle()\" x=\"0\" y=\"0\" width=\"10\" height=\"10\"/>",
    ];

    for snippet in forbidden_snippets {
        let mut pack = base_pack.clone();
        let first = pack
            .symbols
            .first_mut()
            .ok_or("electrical pack has no symbols")?;
        first.geometry.markup = snippet.to_owned();
        assert!(pack.validate().is_err());
    }
    Ok(())
}

#[test]
fn rejects_unsupported_schema_major_version() -> Result<(), Box<dyn std::error::Error>> {
    let mut pack = SymbolPack::load_json_file(pack_path("packs/pid/pack.json"))?;
    pack.manifest.schema_version.major = 2;
    assert!(pack.validate().is_err());
    Ok(())
}
