//! The published `stb-intermediate` schemas under `docs/schema/` are valid JSON Schema
//! documents, and their example document passes the schema it is published with.

use serde_json::Value;
use std::path::PathBuf;

/// The folder holding every published version of the schema.
const SCHEMA_DIR: &str = "../../docs/schema/stb-intermediate";
/// The versions published so far, oldest first.
const VERSIONS: [&str; 7] = [
    "0.1.0", "0.1.1", "0.1.2", "0.1.3", "0.1.4", "0.1.5", "0.1.6",
];
/// The newest version, the one the exporter writes.
const LATEST: &str = "0.1.6";

/// Reads a JSON file under the schema folder.
fn read_json(relative: &str) -> Value {
    // Step 1: resolve the path from this crate's folder.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(SCHEMA_DIR)
        .join(relative);
    // Step 2: read and parse it.
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn every_published_schema_is_a_valid_json_schema() {
    for version in VERSIONS {
        // Step 1: read the schema.
        let schema = read_json(&format!("{version}/schema.json"));
        // Step 2: it must pass the 2020-12 metaschema and compile.
        assert!(jsonschema::meta::is_valid(&schema), "{version} metaschema");
        jsonschema::validator_for(&schema).unwrap_or_else(|e| panic!("{version}: {e}"));
    }
}

#[test]
fn the_example_passes_the_latest_schema() {
    // Step 1: compile the latest schema.
    let schema = read_json(&format!("{LATEST}/schema.json"));
    let validator = jsonschema::validator_for(&schema).expect("compiles");
    // Step 2: the example document must pass it.
    let example = read_json(&format!("{LATEST}/examples/minimal.json"));
    let errors: Vec<String> = validator
        .iter_errors(&example)
        .map(|e| e.to_string())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn each_schema_names_its_own_version() {
    for version in VERSIONS {
        // The $id of a published schema carries its version, so copies cannot be confused.
        let schema = read_json(&format!("{version}/schema.json"));
        let id = schema["$id"].as_str().expect("an $id");
        assert!(id.contains(version), "{version}: {id}");
    }
}
