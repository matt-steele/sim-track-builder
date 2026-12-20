//! Tests for the cross-reference checks.

use super::*;
use crate::files::MemFiles;
use crate::manifest::{Grass, MaterialClass, Terrain, Vegetation};
use crate::testing::{example, example_files, example_with_instances};

/// The `at` of every finding.
fn at(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(|f| f.at.clone()).collect()
}

#[test]
fn check_passes_the_example_and_names_a_broken_reference() {
    assert!(check(&example(), &example_files()).is_empty());
    let mut manifest = example();
    manifest.meshes[0].chunk = "x5_z5".into();
    assert_eq!(
        at(&check(&manifest, &example_files())),
        ["meshes[road_x0_z0].chunk"]
    );
}

#[test]
fn unique_reports_the_second_sighting() {
    let mut findings = Vec::new();
    unique(&mut findings, "chunks", ["a", "b", "a"].into_iter());
    assert_eq!(at(&findings), ["chunks[a]"]);
}

#[test]
fn mesh_refs_checks_surface_materials_group_and_use() {
    let mut manifest = example();
    let mesh = &mut manifest.meshes[0];
    mesh.surface = None;
    mesh.materials.insert("paint".into(), "missing".into());
    mesh.lod_group = Some("far".into());
    manifest.lod_groups.push(crate::manifest::LodGroup {
        id: "near".into(),
        distances_m: vec![],
    });
    let mut findings = Vec::new();
    mesh_refs(&mut findings, &manifest);
    let expected = [
        "meshes[road_x0_z0].surface",
        "meshes[road_x0_z0].materials.paint",
        "meshes[road_x0_z0].lod_group",
    ];
    assert_eq!(at(&findings), expected);
    manifest.meshes[0].surface = Some("ice".into());
    manifest.meshes[0].render = false;
    manifest.meshes[0].collision = false;
    findings.clear();
    mesh_refs(&mut findings, &manifest);
    assert!(findings[0].message.contains("ice"));
    assert_eq!(
        findings.last().expect("warning").severity,
        crate::finding::Severity::Warning
    );
}

#[test]
fn instance_refs_checks_chunk_and_meshes() {
    let (mut manifest, _) = example_with_instances(1);
    manifest.instances[0].chunk = "x1_z1".into();
    manifest.instances[0].mesh_lods.push("tree".into());
    let mut findings = Vec::new();
    instance_refs(&mut findings, &manifest);
    assert_eq!(
        at(&findings),
        [
            "instances[rock_x0_z0].chunk",
            "instances[rock_x0_z0].mesh_lods"
        ]
    );
}

#[test]
fn file_ref_wants_the_right_folder_and_an_existing_file() {
    let files = example_files();
    let mut findings = Vec::new();
    file_ref(
        &mut findings,
        "a",
        "meshes/road_x0_z0.glb",
        "meshes",
        &files,
    );
    file_ref(
        &mut findings,
        "b",
        "textures/road_x0_z0.glb",
        "meshes",
        &files,
    );
    file_ref(&mut findings, "c", "meshesx/road.glb", "meshes", &files);
    file_ref(&mut findings, "d", "meshes/none.glb", "meshes", &files);
    assert_eq!(at(&findings), ["b", "c", "d"]);
    assert!(findings[2].message.contains("not in the package"));
}

#[test]
fn named_files_and_referenced_paths_cover_every_part() {
    let (mut manifest, _) = example_with_instances(1);
    manifest.lighting.sky.hdri = Some("textures/sky.exr".into());
    manifest.terrain = Some(Terrain {
        origin: [0.0, 0.0],
        cell_size_m: 2.0,
        size: [4, 4],
        height: "maps/h.exr".into(),
        materials: vec![MaterialClass::Dirt],
        material_map: "maps/m.png".into(),
        color_map: Some("maps/c.png".into()),
        hole_map: Some("maps/holes.png".into()),
    });
    let grass = Grass {
        density_map: "maps/gd.png".into(),
        height_map: "maps/gh.png".into(),
        color_map: "maps/gc.png".into(),
        look: None,
    };
    manifest.vegetation = Some(Vegetation { grass: Some(grass) });
    let named = named_files(&manifest);
    assert_eq!(named[0].0, "materials[asphalt_main].maps.albedo");
    assert_eq!(named.len(), 2 + 1 + 2 + 1 + 4 + 3 + 1);
    let paths = referenced_paths(&manifest);
    assert!(paths.contains("maps/holes.png") && paths.contains("impostors/rock.png"));
    assert!(paths.contains("physics/road_surface.bin"));
    let findings = check(&manifest, &MemFiles::default());
    assert_eq!(findings.len(), named.len());
}

#[test]
fn id_lists_cover_every_list_with_ids() {
    let (mut manifest, _) = example_with_instances(1);
    manifest.lod_groups.push(crate::manifest::LodGroup {
        id: "g".into(),
        distances_m: vec![],
    });
    manifest.cameras.push(crate::manifest::Camera {
        id: "c".into(),
        position: [0.0; 3],
        forward: [1.0, 0.0, 0.0],
        fov_deg: 40.0,
    });
    let lists = id_lists(&manifest);
    assert_eq!(lists.len(), 9);
    assert!(lists.iter().all(|(_, ids)| !ids.is_empty()), "{lists:?}");
    assert_eq!(lists[8].1, ["grid 0"]);
}
