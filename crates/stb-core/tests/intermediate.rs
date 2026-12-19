//! The contract document the editor writes for the Blender Toolkit passes the published
//! schema, for every fixture track the validator already exports (T-244).

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, SCHEMA_VERSION};

/// The folder of fixture tracks shared with the validator.
const FIXTURES: &str = "../stb-validate/tests/fixtures";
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

/// The fixture tracks checked: one for each thing the document describes (kerbs, walls,
/// trees, areas, sectors, timing, profiles, relief, terrain curves, imported ground,
/// pit lanes, bridges, a hill climb that is not a circuit) and two large real circuits.
const FIXTURE_NAMES: [&str; 17] = [
    "aurelia-hillclimb",
    "band-circuit",
    "cholla-pit-circuit",
    "ground-import-circuit",
    "hillclimb-point-to-point",
    "hilly-circuit",
    "kerb-circuit",
    "large-circuit",
    "legacy-chicane-circuit",
    "overpass-circuit",
    "pit-crossing-circuit",
    "profiled-circuit",
    "relief-circuit",
    "sector-circuit",
    "terrain-curve-circuit",
    "trees-circuit",
    "walls-circuit",
];

/// The names of the fixtures checked.
fn fixture_names() -> Vec<String> {
    FIXTURE_NAMES.iter().map(|n| (*n).to_owned()).collect()
}

/// Builds fixture `name` and returns the schema's complaints about its document.
fn complaints(validator: &jsonschema::Validator, name: &str) -> Vec<String> {
    let (_, packet) = editor_for(name)
        .build_intermediate(&ExportSpec::new("fixture"))
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    validator
        .iter_errors(&packet.document)
        .take(5)
        .map(|e| format!("{name}: {e} at {}", e.instance_path()))
        .collect()
}

#[test]
fn every_fixture_track_writes_a_document_that_passes_the_schema() {
    let validator = validator();
    let names = fixture_names();
    // Build them on several threads, one slice of the list each, since each takes seconds.
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let per_worker = names.len().div_ceil(workers);
    let failures: Vec<String> = std::thread::scope(|scope| {
        let handles: Vec<_> = names
            .chunks(per_worker)
            .map(|chunk| {
                let validator = &validator;
                scope.spawn(move || {
                    chunk
                        .iter()
                        .flat_map(|name| complaints(validator, name))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a fixture panicked"))
            .collect()
    });
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn a_custom_mesh_and_a_picture_sign_pass_the_schema() {
    use stb_core::scenery::StructureKind;
    use stb_core::scenery::custom::{CustomMaterial, CustomMesh, MeshPart};
    use stb_core::texture::{Image, encode_png};
    let mut editor = editor_for("band-circuit");
    let at = editor.layout().samples[0].pose;
    let wedge = CustomMesh {
        name: "wedge.fbx".into(),
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0]; 3],
        parts: vec![MeshPart {
            material: 0,
            indices: vec![0, 1, 2],
        }],
        materials: vec![CustomMaterial {
            name: "m".into(),
            colour: [0.5; 3],
            image: None,
        }],
        images: Vec::new(),
    };
    editor
        .add_custom_mesh(wedge, (at.x + 40.0, -at.y + 40.0), 1)
        .expect("custom placed");
    let sign = editor
        .add_structure(StructureKind::Banner, (at.x + 70.0, -at.y + 70.0), 2)
        .expect("banner placed");
    let png = encode_png(&Image::new(2, 2, vec![150; 16]).expect("image")).expect("png");
    editor
        .set_sign_image(&sign, "logo.png", &png, 3)
        .expect("picture set");
    let (_, packet) = editor
        .build_intermediate(&ExportSpec::new("custom"))
        .expect("builds");
    let complaints: Vec<String> = validator()
        .iter_errors(&packet.document)
        .take(5)
        .map(|e| format!("{e} at {}", e.instance_path()))
        .collect();
    assert!(complaints.is_empty(), "{complaints:?}");
    let decor = packet.document["decor"].as_array().expect("decor list");
    assert_eq!(decor.len(), 2);
}
