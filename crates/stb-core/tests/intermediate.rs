//! The contract document the editor writes for the Blender Toolkit passes the published
//! schema, for every fixture track the validator already exports (T-244).

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, SCHEMA_VERSION};

/// The folder of fixture tracks shared with the validator.
const FIXTURES: &str = "../stb-validate/tests/fixtures";
/// Fewest fixtures the folder is expected to hold, so an empty folder cannot pass.
const MIN_FIXTURES: usize = 25;
/// Where the published schemas are.
const SCHEMA_DIR: &str = "../../docs/schema/stb-intermediate";

/// Opens fixture `name` in an editor.
fn editor_for(name: &str) -> Editor {
    let path = format!("{}/{FIXTURES}/{name}.stbtrack", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("fixture exists");
    let mut editor = Editor::default();
    editor
        .open(open_file(&text).expect("fixture reads"), 0)
        .expect("fixture opens");
    editor
}

/// The latest schema, compiled.
fn validator() -> jsonschema::Validator {
    let path = format!(
        "{}/{SCHEMA_DIR}/{SCHEMA_VERSION}/schema.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let schema = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

#[test]
fn every_fixture_track_writes_a_document_that_passes_the_schema() {
    let validator = validator();
    let mut names: Vec<String> =
        std::fs::read_dir(format!("{}/{FIXTURES}", env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .filter_map(|e| {
                e.ok()?
                    .path()
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
            })
            .collect();
    names.sort();
    let mut checked = 0;
    for name in names {
        let editor = editor_for(&name);
        let (_, packet) = editor
            .build_intermediate(&ExportSpec::new("fixture"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let errors: Vec<String> = validator
            .iter_errors(&packet.document)
            .take(5)
            .map(|e| format!("{} at {}", e, e.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{name}: {errors:?}");
        checked += 1;
    }
    // Every fixture is checked, none skipped.
    assert!(checked >= MIN_FIXTURES, "only {checked} fixtures");
}
