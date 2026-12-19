//! Shared test data: the published example manifest and an in-memory package for it.

use crate::files::MemFiles;
use crate::instances;
use crate::manifest::Manifest;
use crate::road_surface::RoadGrid;

/// The example manifest from the published spec, as text.
pub fn example_json() -> String {
    include_str!("../../../docs/stbg/0.2.0/examples/minimal.manifest.json").to_string()
}

/// The example manifest, parsed.
pub fn example() -> Manifest {
    Manifest::parse(&example_json()).expect("example parses")
}

/// A minimal valid GLB header (magic, version 2, length) with no content after it.
pub fn glb_bytes() -> Vec<u8> {
    let mut bytes = b"glTF".to_vec();
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&12u32.to_le_bytes());
    bytes
}

/// Every file the example names, with valid headers.
pub fn example_files() -> MemFiles {
    let mut files = MemFiles::default();
    for path in ["textures/asphalt_albedo.png", "textures/asphalt_normal.png"] {
        files.files.insert(path.into(), b"\x89PNG".to_vec());
    }
    files
        .files
        .insert("meshes/road_x0_z0.glb".into(), glb_bytes());
    files.files.insert(
        "physics/road_surface.bin".into(),
        RoadGrid {
            columns: 4,
            rows: 3,
            heights: vec![0.0; 12],
            surfaces: vec![0; 12],
        }
        .encode(),
    );
    files
}

/// The example with one instance set of `count` transforms, and its files.
pub fn example_with_instances(count: u32) -> (Manifest, MemFiles) {
    let mut manifest = example();
    let mut files = example_files();
    let transforms = vec![instances::translation([1.0, 0.0, 2.0]); count as usize];
    files.files.insert(
        "instances/rock_x0_z0.bin".into(),
        instances::encode(&transforms),
    );
    files
        .files
        .insert("impostors/rock.png".into(), b"\x89PNG".to_vec());
    manifest.instances.push(crate::manifest::InstanceSet {
        id: "rock_x0_z0".into(),
        species: "rock".into(),
        file: "instances/rock_x0_z0.bin".into(),
        chunk: "x0_z0".into(),
        count,
        mesh_lods: vec!["road_x0_z0".into()],
        impostor: Some("impostors/rock.png".into()),
    });
    (manifest, files)
}

/// Writes the example package (manifest and files) into a new temporary folder.
pub fn write_example_package() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    std::fs::write(dir.path().join(crate::MANIFEST_FILE), example_json()).expect("write");
    for (path, bytes) in example_files().files {
        let disk = dir.path().join(&path);
        std::fs::create_dir_all(disk.parent().expect("parent")).expect("mkdir");
        std::fs::write(disk, bytes).expect("write");
    }
    dir
}

/// The example with a 4 x 3 road surface grid (a flat 12 m road, surface 0), and its file.
pub fn example_with_road() -> (Manifest, MemFiles) {
    let manifest = example();
    let road = manifest
        .road_surface
        .as_ref()
        .expect("example has a road surface");
    let grid = RoadGrid {
        columns: road.columns,
        rows: road.rows,
        heights: vec![0.0; road.cells() as usize],
        surfaces: vec![0; road.cells() as usize],
    };
    let mut files = example_files();
    files.files.insert(road.file.clone(), grid.encode());
    (manifest, files)
}
