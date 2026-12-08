//! Integration tests for JSON symbol packs and `SymbolCatalog`.

#![cfg(feature = "json")]

use std::path::PathBuf;

use symblr::{SymbolCatalog, SymbolDiscipline, SymbolPack};

fn pack_path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel)
}

#[test]
fn load_starter_packs_via_catalog() -> Result<(), Box<dyn std::error::Error>> {
    let paths = [
        pack_path("packs/pid/pack.json"),
        pack_path("packs/water/pack.json"),
    ];
    let catalog = SymbolCatalog::load_packs(&paths)?;

    assert_eq!(catalog.manifests().len(), 2);
    assert_eq!(catalog.manifests()[0].data_license, "CC0-1.0");
    assert_eq!(catalog.manifests()[1].data_license, "CC0-1.0");
    assert_eq!(catalog.registry().len(), 18);

    catalog.registry().validate_all()?;

    let valve = catalog
        .get("pid.valve.control")
        .ok_or("missing pid.valve.control")?;
    assert_eq!(valve.discipline, SymbolDiscipline::Pid);
    assert_eq!(valve.ports.len(), 3);

    let clarifier = catalog
        .get("water.basin.clarifier")
        .ok_or("missing water.basin.clarifier")?;
    assert_eq!(clarifier.discipline, SymbolDiscipline::Water);
    assert_eq!(clarifier.ports.len(), 3);
    Ok(())
}

#[test]
fn pack_json_roundtrip_and_duplicate_rejection() -> Result<(), Box<dyn std::error::Error>> {
    let pid_pack = SymbolPack::load_json_file(pack_path("packs/pid/pack.json"))?;
    let serialized = pid_pack.to_json_string()?;
    let reparsed = SymbolPack::from_json_str(&serialized)?;
    assert_eq!(pid_pack, reparsed);

    let mut catalog = SymbolCatalog::new();
    catalog.load_pack(pid_pack.clone())?;
    assert!(catalog.load_pack(pid_pack).is_err());
    Ok(())
}

#[test]
fn rejects_unsupported_schema_major_version() -> Result<(), Box<dyn std::error::Error>> {
    let mut pack = SymbolPack::load_json_file(pack_path("packs/pid/pack.json"))?;
    pack.manifest.schema_version.major = 2;
    assert!(pack.validate().is_err());
    Ok(())
}
