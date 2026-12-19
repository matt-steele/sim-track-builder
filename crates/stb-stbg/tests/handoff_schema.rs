//! The published handoff spec agrees with the code: the schema is valid, the example passes
//! it and parses, and what the code writes passes the schema.

use serde_json::Value;
use stb_stbg::handoff::Handoff;

/// Reads a JSON file from the published handoff spec folder.
fn spec_json(name: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/stbg/handoff/");
    let text = std::fs::read_to_string(format!("{path}{name}")).expect("spec file");
    serde_json::from_str(&text).expect("spec file is JSON")
}

#[test]
fn schema_is_valid_and_the_example_passes_it_and_parses() {
    let schema = spec_json("handoff.schema.json");
    assert!(jsonschema::meta::is_valid(&schema));
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let example = spec_json("examples/minimal.handoff.json");
    let errors: Vec<String> = validator
        .iter_errors(&example)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let handoff = Handoff::parse(&example.to_string()).expect("example parses");
    // What the code writes passes the schema too.
    let written: Value = serde_json::to_value(&handoff).expect("serialises");
    assert!(validator.is_valid(&written));
}

#[test]
fn schema_and_code_refuse_the_same_typo_and_a_chunk_field() {
    let schema = spec_json("handoff.schema.json");
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let mut typo = spec_json("examples/minimal.handoff.json");
    typo["meshes"][0]["postion"] = typo["meshes"][0]["position"].take();
    assert!(!validator.is_valid(&typo));
    assert!(Handoff::parse(&typo.to_string()).is_err());
    let mut chunk = spec_json("examples/minimal.handoff.json");
    chunk["meshes"][0]["chunk"] = "x0_z0".into();
    assert!(!validator.is_valid(&chunk));
    assert!(Handoff::parse(&chunk.to_string()).is_err());
}
