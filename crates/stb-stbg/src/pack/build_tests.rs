//! Tests for chunk assignment and manifest assembly.

use std::collections::BTreeMap;

use super::*;
use crate::check::check_manifest;
use crate::files::MemFiles;
use crate::testing::{example_handoff, example_placements};

/// Plans the example handoff with `count` rocks.
fn planned(count: u32) -> Plan {
    let handoff = example_handoff(count);
    let placements = BTreeMap::from([("rock".to_string(), example_placements(count))]);
    plan(&handoff, &placements).expect("plans")
}

#[test]
fn plan_assigns_each_instance_to_the_chunk_its_origin_falls_in() {
    let plan = planned(3);
    // Rocks at x = 450, 750, 1050: two in x0_z0, one in x1_z0.
    let sets: Vec<(&str, u32)> = plan
        .manifest
        .instances
        .iter()
        .map(|s| (s.chunk.as_str(), s.count))
        .collect();
    assert_eq!(sets, [("x0_z0", 2), ("x1_z0", 1)]);
    assert_eq!(plan.manifest.instances[1].id, "rock_x1_z0");
    assert!(plan.buffers.contains_key("instances/rock_x1_z0.bin"));
    let ids: Vec<&str> = plan.manifest.chunks.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["x0_z0", "x1_z0"]);
}

#[test]
fn plan_rebases_in_f64_so_far_positions_keep_their_precision() {
    let mut handoff = example_handoff(1);
    let far = 12_345.678_9_f64;
    handoff.meshes[0].position = [far, 10.0, -far];
    let placements = BTreeMap::from([("rock".to_string(), example_placements(1))]);
    let plan = plan(&handoff, &placements).expect("plans");
    let mesh = &plan.manifest.meshes[0];
    let chunk = plan
        .manifest
        .chunks
        .iter()
        .find(|c| c.id == mesh.chunk)
        .expect("chunk");
    assert_eq!(chunk.id, "x12_z-13");
    // Chunk origin is the square's centre; the offset is the exact remainder.
    assert_eq!(chunk.origin[0], 12_500.0);
    assert!((f64::from(mesh.offset[0]) - (far - 12_500.0)).abs() < 1e-3);
}

#[test]
fn plan_sizes_chunks_from_meshes_and_rotated_instances_and_passes_the_checker() {
    let mut handoff = example_handoff(1);
    // Turn the rock a quarter about Y and raise it: its box must still fit the chunk bounds.
    let mut t = example_placements(1);
    t[0] = [
        0.0, 0.0, 1.0, 450.0, 0.0, 1.0, 0.0, 20.0, -1.0, 0.0, 0.0, 500.0,
    ];
    handoff.meshes[1].bounds_max = [1.0, 2.0, 1.0];
    let placements = BTreeMap::from([("rock".to_string(), t)]);
    let plan = plan(&handoff, &placements).expect("plans");
    let chunk = &plan.manifest.chunks[0];
    // Height range 12.5 + (-2..3) road and 20 + (-1..2) rock: [10.5, 22] -> middle 16.25.
    assert!((chunk.origin[1] - 16.25).abs() < 1e-9);
    assert!(chunk.bounds_max[1] >= 5.75 - 1e-6);
    let mut files = MemFiles::default();
    files
        .files
        .insert("meshes/rock_lod0.glb".into(), crate::testing::glb_bytes());
    for (path, bytes) in crate::testing::example_files().files {
        files.files.insert(path, bytes);
    }
    for (path, bytes) in &plan.buffers {
        files.files.insert(path.clone(), bytes.clone());
    }
    let findings = check_manifest(&plan.manifest, &files);
    assert!(
        findings
            .iter()
            .all(|f| f.severity != crate::finding::Severity::Error),
        "{findings:?}"
    );
}

#[test]
fn plan_names_each_unusable_input() {
    let placements = BTreeMap::from([("rock".to_string(), example_placements(1))]);
    let mut bad_size = example_handoff(1);
    bad_size.world.chunk_size_m = 0.0;
    assert!(
        plan(&bad_size, &placements)
            .unwrap_err()
            .contains("chunk_size_m")
    );
    assert!(
        plan(&example_handoff(1), &BTreeMap::new())
            .unwrap_err()
            .contains("instances[rock]")
    );
    let mut unknown = example_handoff(1);
    unknown.instances[0].mesh_lods = vec!["ghost".into()];
    assert!(plan(&unknown, &placements).unwrap_err().contains("ghost"));
    let mut empty = example_handoff(1);
    empty.instances[0].mesh_lods.clear();
    assert!(
        plan(&empty, &placements)
            .unwrap_err()
            .contains("mesh_lods is empty")
    );
}

#[test]
fn rebase_moves_only_the_origin_column() {
    let t = [
        0.0, 0.0, 1.0, 1500.5, 0.0, 1.0, 0.0, 7.0, -1.0, 0.0, 0.0, -20.25,
    ];
    let local = rebase(&t, [1500.0, 5.0, -20.0]);
    assert_eq!(
        local,
        [
            0.0, 0.0, 1.0, 0.5, 0.0, 1.0, 0.0, 2.0, -1.0, 0.0, 0.0, -0.25
        ]
    );
}
