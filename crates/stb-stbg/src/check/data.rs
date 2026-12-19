//! Data rules: instance buffer headers and lengths, GLB headers, terrain limits, LOD
//! distances and material parameters. Files are read only as far as their headers.

use crate::MAX_TERRAIN_MATERIALS;
use crate::files::PackageFiles;
use crate::finding::Finding;
use crate::instances;
use crate::manifest::{Manifest, Param};

/// Bytes of a GLB header: magic, version, total length.
const GLB_HEADER_LEN: usize = 12;
/// glTF container version this format uses.
const GLB_VERSION: u32 = 2;

/// Checks every data rule.
#[must_use]
pub fn check(manifest: &Manifest, files: &dyn PackageFiles) -> Vec<Finding> {
    // Binary headers first (they need the files), then the manifest-only rules.
    let mut findings = Vec::new();
    for set in &manifest.instances {
        if let Some(why) = instance_problem(&set.file, set.count, files) {
            findings.push(Finding::error(format!("instances[{}].file", set.id), why));
        }
    }
    for mesh in &manifest.meshes {
        if let Some(why) = glb_problem(&mesh.file, files) {
            findings.push(Finding::error(format!("meshes[{}].file", mesh.id), why));
        }
    }
    findings.extend(check_values(manifest));
    findings
}

/// What is wrong with an instance buffer, if anything; a missing file is left to the
/// reference check.
#[must_use]
pub fn instance_problem(path: &str, count: u32, files: &dyn PackageFiles) -> Option<String> {
    // Length from the package, count from the header; both must match the manifest.
    let len = files.len(path)?;
    let header = match files.read_prefix(path, instances::HEADER_LEN) {
        Ok(bytes) => bytes,
        Err(e) => return Some(format!("cannot be read: {e}")),
    };
    match instances::read_header(&header) {
        Err(why) => Some(why),
        Ok(found) if found != count => Some(format!(
            "holds {found} instances, the manifest says {count}"
        )),
        Ok(_) if len != instances::expected_len(count) => Some(format!(
            "is {len} bytes, expected {} for {count} instances",
            instances::expected_len(count)
        )),
        Ok(_) => None,
    }
}

/// What is wrong with a GLB's header, if anything; a missing file is left to the reference
/// check.
#[must_use]
pub fn glb_problem(path: &str, files: &dyn PackageFiles) -> Option<String> {
    // Magic `glTF`, container version 2; the body is the runtime's to load.
    files.len(path)?;
    let header = match files.read_prefix(path, GLB_HEADER_LEN) {
        Ok(bytes) => bytes,
        Err(e) => return Some(format!("cannot be read: {e}")),
    };
    if header.len() < GLB_HEADER_LEN || &header[..4] != b"glTF" {
        return Some("is not a binary glTF file".into());
    }
    let version = u32::from_le_bytes([header[4], header[5], header[6], header[7]]);
    (version != GLB_VERSION).then(|| format!("is glTF version {version}, expected {GLB_VERSION}"))
}

/// Manifest-only value rules: terrain limits, LOD distances, parameter shapes.
#[must_use]
pub fn check_values(manifest: &Manifest) -> Vec<Finding> {
    // Each rule reads one part of the manifest.
    let mut findings = Vec::new();
    if let Some(terrain) = &manifest.terrain {
        if terrain.materials.len() > MAX_TERRAIN_MATERIALS {
            findings.push(Finding::error(
                "terrain.materials",
                format!("at most {MAX_TERRAIN_MATERIALS} material slots"),
            ));
        }
        if terrain.size.iter().any(|&n| n < 2) || terrain.cell_size_m <= 0.0 {
            findings.push(Finding::error(
                "terrain.size",
                "needs at least 2 x 2 samples and a positive cell size",
            ));
        }
    }
    for group in &manifest.lod_groups {
        let ascending = group.distances_m.windows(2).all(|w| w[0] < w[1]);
        if !ascending || group.distances_m.iter().any(|&d| d <= 0.0) {
            findings.push(Finding::error(
                format!("lod_groups[{}].distances_m", group.id),
                "positive and ascending",
            ));
        }
    }
    for material in &manifest.materials {
        for (name, param) in &material.params {
            if matches!(param, Param::Color(c) if c.len() != 3 && c.len() != 4) {
                findings.push(Finding::error(
                    format!("materials[{}].params.{name}", material.id),
                    "a colour has 3 or 4 numbers",
                ));
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::MemFiles;
    use crate::manifest::{LodGroup, MaterialClass, Terrain};
    use crate::testing::{example_files, example_with_instances, glb_bytes};

    #[test]
    fn check_passes_valid_instances_and_names_bad_files() {
        let (manifest, mut files) = example_with_instances(3);
        assert!(check(&manifest, &files).is_empty());
        files
            .files
            .insert("meshes/road_x0_z0.glb".into(), b"OBJ".to_vec());
        files
            .files
            .insert("instances/rock_x0_z0.bin".into(), instances::encode(&[]));
        let at: Vec<String> = check(&manifest, &files).into_iter().map(|f| f.at).collect();
        assert_eq!(
            at,
            ["instances[rock_x0_z0].file", "meshes[road_x0_z0].file"]
        );
    }

    #[test]
    fn instance_problem_checks_header_count_and_length() {
        let (_, mut files) = example_with_instances(2);
        let path = "instances/rock_x0_z0.bin";
        assert_eq!(instance_problem(path, 2, &files), None);
        assert!(
            instance_problem(path, 3, &files)
                .expect("count")
                .contains("manifest says 3")
        );
        files.files.get_mut(path).expect("present").push(0);
        assert!(
            instance_problem(path, 2, &files)
                .expect("length")
                .contains("bytes")
        );
        files.files.insert(path.into(), b"NOPE".repeat(4));
        assert!(
            instance_problem(path, 2, &files)
                .expect("magic")
                .contains("STBI")
        );
        assert_eq!(instance_problem("instances/none.bin", 2, &files), None);
    }

    #[test]
    fn glb_problem_checks_magic_and_version() {
        let mut files = MemFiles::default();
        files.files.insert("meshes/a.glb".into(), glb_bytes());
        assert_eq!(glb_problem("meshes/a.glb", &files), None);
        let mut v1 = glb_bytes();
        v1[4] = 1;
        files.files.insert("meshes/a.glb".into(), v1);
        assert!(
            glb_problem("meshes/a.glb", &files)
                .expect("v1")
                .contains("version 1")
        );
        files.files.insert("meshes/a.glb".into(), b"glTF".to_vec());
        assert!(
            glb_problem("meshes/a.glb", &files)
                .expect("short")
                .contains("binary glTF")
        );
        assert_eq!(glb_problem("meshes/none.glb", &example_files()), None);
    }

    #[test]
    fn check_values_names_terrain_lod_and_colour_problems() {
        let (mut manifest, _) = example_with_instances(0);
        manifest.terrain = Some(Terrain {
            origin: [0.0, 0.0],
            cell_size_m: 1.0,
            size: [1, 8],
            height: "maps/h.exr".into(),
            materials: vec![MaterialClass::Dirt; 33],
            material_map: "maps/m.png".into(),
            color_map: None,
            hole_map: None,
        });
        manifest.lod_groups.push(LodGroup {
            id: "trees".into(),
            distances_m: vec![200.0, 100.0],
        });
        manifest.lod_groups.push(LodGroup {
            id: "rocks".into(),
            distances_m: vec![-1.0, 100.0],
        });
        manifest.materials[0]
            .params
            .insert("tint".into(), Param::Color(vec![1.0, 1.0]));
        let at: Vec<String> = check_values(&manifest).into_iter().map(|f| f.at).collect();
        let expected = [
            "terrain.materials",
            "terrain.size",
            "lod_groups[trees].distances_m",
            "lod_groups[rocks].distances_m",
            "materials[asphalt_main].params.tint",
        ];
        assert_eq!(at, expected);
    }
}
