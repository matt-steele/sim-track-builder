//! The published spec files agree with the code: the schema is valid JSON Schema, the
//! example passes it and the checker, and the schema's class list is the code's.

use serde_json::Value;
use stb_stbg::manifest::{Manifest, MaterialClass};

/// Reads a JSON file from the published 0.2.0 spec folder.
fn spec_json(name: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/stbg/0.2.0/");
    let text = std::fs::read_to_string(format!("{path}{name}")).expect("spec file");
    serde_json::from_str(&text).expect("spec file is JSON")
}

#[test]
fn schema_is_valid_and_the_example_passes_it() {
    let schema = spec_json("manifest.schema.json");
    assert!(jsonschema::meta::is_valid(&schema));
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let example = spec_json("examples/minimal.manifest.json");
    let errors: Vec<String> = validator
        .iter_errors(&example)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn what_the_code_writes_passes_the_schema() {
    let schema = spec_json("manifest.schema.json");
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let manifest: Manifest =
        serde_json::from_value(spec_json("examples/minimal.manifest.json")).expect("parses");
    let written: Value = serde_json::from_str(&manifest.to_json()).expect("JSON");
    assert!(validator.is_valid(&written));
}

#[test]
fn schema_and_code_refuse_the_same_typo() {
    let schema = spec_json("manifest.schema.json");
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let mut example = spec_json("examples/minimal.manifest.json");
    example["world"]["chunk_sise_m"] = example["world"]["chunk_size_m"].take();
    example["world"]
        .as_object_mut()
        .expect("object")
        .remove("chunk_size_m");
    assert!(!validator.is_valid(&example));
    assert!(Manifest::parse(&example.to_string()).is_err());
}

#[test]
fn schema_material_classes_match_the_code() {
    let schema = spec_json("manifest.schema.json");
    let listed = schema["$defs"]["material_class"]["enum"]
        .as_array()
        .expect("enum")
        .clone();
    let code: Vec<Value> = MaterialClass::ALL
        .iter()
        .map(|c| serde_json::to_value(c).expect("serialises"))
        .collect();
    assert_eq!(listed, code);
}

#[test]
fn schema_and_code_refuse_an_unknown_road_surface_field() {
    let schema = spec_json("manifest.schema.json");
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    let mut example = spec_json("examples/minimal.manifest.json");
    assert!(validator.is_valid(&example));
    example["road_surface"]["acros_min_m"] = serde_json::json!(1.0);
    assert!(!validator.is_valid(&example));
    assert!(Manifest::parse(&example.to_string()).is_err());
}
