//! Golden test for tree bands (T-043): the walls circuit with four bands exports
//! `ksTree` chunks that pass `stb-validate`, and no tree mesh is ground or a wall.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, TrackFiles, write_files};
use stb_core::kn5::probe::is_ground_mesh;
use stb_core::kn5::{NodeKind, read_kn5};
use stb_core::scene::{TREE_MESH_PREFIX, TREE_SHADER};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{TEXTURE_SIDE, validate};

#[test]
fn tree_bands_export_as_ks_tree_chunks_and_validate() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/trees-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.tree_bands().len(), 4);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let trees: usize = editor
        .band_trees()
        .unwrap()
        .iter()
        .map(|b| b.trees.len())
        .sum();
    assert!(trees > 200, "{trees}");
    let mut spec = ExportSpec::new("trees_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    assert_trees_are_visual(&built.files);
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = validate(&folder).to_text();
    for check in [
        "kn5",
        "vertex-limit",
        "textures",
        "ground-gaps",
        "spawn-height",
    ] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    assert!(!text.contains("error:"), "{text}");
}

/// Asserts the track has tree meshes, each visual only and drawn with `ksTree`.
fn assert_trees_are_visual(files: &TrackFiles) {
    let kn5_file = files
        .files
        .iter()
        .find(|f| f.path == "trees_circuit.kn5")
        .unwrap();
    let kn5 = read_kn5(&kn5_file.bytes).unwrap();
    let tree_nodes: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.starts_with(TREE_MESH_PREFIX))
        .collect();
    assert!(!tree_nodes.is_empty());
    for node in &tree_nodes {
        assert!(!is_ground_mesh(&node.name) && !node.name.contains("WALL"));
        let NodeKind::Mesh(mesh) = &node.kind else {
            panic!("{} is not a mesh", node.name);
        };
        assert_eq!(kn5.materials[mesh.material as usize].shader, TREE_SHADER);
    }
}
