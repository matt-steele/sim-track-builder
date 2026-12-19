//! Golden test for placed structures (T-047): a circuit with one structure of each kind
//! beside the road exports visual-only `STRUCT_` meshes that pass `stb-validate`.

use stb_core::editor::{Editor, open_file};
use stb_core::export::ExportSpec;
use stb_core::export::write_files;
use stb_core::kn5::probe::is_ground_mesh;
use stb_core::kn5::{NodeKind, read_kn5};
use stb_core::scenery::{STRUCTURE_MESH_PREFIX, StructureKind};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{TEXTURE_SIDE, validate};

/// How far beside the start the structures stand, metres.
const BESIDE_M: f64 = 40.0;
/// How far apart along the road the structures stand, metres.
const APART_M: f64 = 30.0;

/// The kinds drawn as plain boxes; a custom item needs a loaded mesh, tested on its own.
fn plain_kinds() -> Vec<StructureKind> {
    StructureKind::ALL
        .into_iter()
        .filter(|k| *k != StructureKind::Custom)
        .collect()
}

#[test]
#[allow(clippy::too_many_lines, reason = "one export, read step by step")]
fn placed_structures_export_as_visual_meshes_and_validate() {
    // Step 1: open a circuit and put one structure of each kind beside the start.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/grid-circuit.stbtrack"
    );
    let mut editor = Editor::default();
    editor
        .open(
            open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap(),
            0,
        )
        .unwrap();
    let start = editor.layout().samples[0].pose;
    for (n, kind) in plain_kinds().into_iter().enumerate() {
        let along = APART_M * n as f64;
        editor
            .add_structure(kind, (start.x + along, -start.y + BESIDE_M), 1 + n as u64)
            .unwrap();
    }
    // Step 2: export it.
    let mut spec = ExportSpec::new("structures_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let file = built
        .files
        .files
        .iter()
        .find(|f| f.path == "structures_circuit.kn5")
        .unwrap();
    let kn5 = read_kn5(&file.bytes).unwrap();
    // Step 3: every kind is there, each box visual only.
    let nodes: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.starts_with(STRUCTURE_MESH_PREFIX))
        .collect();
    for kind in plain_kinds() {
        let tag = format!("{STRUCTURE_MESH_PREFIX}{}_", kind.name());
        assert!(nodes.iter().any(|n| n.name.starts_with(&tag)), "{tag}");
    }
    for node in &nodes {
        assert!(!is_ground_mesh(&node.name) && !node.name.contains("WALL"));
        assert!(matches!(node.kind, NodeKind::Mesh(_)));
    }
    // Step 3b: each solid structure has hidden wall copies for the physics.
    let hidden = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("WALL") && matches!(&n.kind, NodeKind::Mesh(m) if !m.visible))
        .count();
    assert!(hidden >= plain_kinds().len(), "{hidden}");
    // Step 4: the validator is happy with it.
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = validate(&folder).to_text();
    for check in ["kn5", "vertex-limit", "textures", "ground-gaps"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    assert!(!text.contains("error:"), "{text}");
}
