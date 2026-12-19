//! Cross-references: ids are unique, every id a field names exists, and every file the
//! manifest names exists in the right folder.

use std::collections::{BTreeSet, HashSet};

use crate::files::PackageFiles;
use crate::finding::Finding;
use crate::manifest::Manifest;

/// Checks ids and file references.
#[must_use]
pub fn check(manifest: &Manifest, files: &dyn PackageFiles) -> Vec<Finding> {
    // Duplicates first, then every reference, then every named file.
    let mut findings = Vec::new();
    for (list, ids) in id_lists(manifest) {
        unique(&mut findings, list, ids.iter().map(String::as_str));
    }
    mesh_refs(&mut findings, manifest);
    instance_refs(&mut findings, manifest);
    for (at, path, dir) in named_files(manifest) {
        file_ref(&mut findings, &at, path, dir, files);
    }
    findings
}

/// Every list whose entries need unique ids, with those ids; spawns are keyed by kind and
/// index.
fn id_lists(m: &Manifest) -> Vec<(&'static str, Vec<String>)> {
    // Collect owned ids so every list has the same shape.
    fn ids<T>(items: &[T], id: impl Fn(&T) -> &str) -> Vec<String> {
        items.iter().map(|item| id(item).to_string()).collect()
    }
    vec![
        ("chunks", ids(&m.chunks, |c| &c.id)),
        ("surfaces", ids(&m.surfaces, |s| &s.id)),
        ("materials", ids(&m.materials, |x| &x.id)),
        ("meshes", ids(&m.meshes, |x| &x.id)),
        ("lod_groups", ids(&m.lod_groups, |g| &g.id)),
        ("instances", ids(&m.instances, |i| &i.id)),
        ("timing.gates", ids(&m.timing.gates, |g| &g.id)),
        ("cameras", ids(&m.cameras, |c| &c.id)),
        (
            "spawns",
            m.spawns
                .iter()
                .map(|s| format!("{:?} {}", s.kind, s.index).to_lowercase())
                .collect(),
        ),
    ]
}

/// Reports every id that appears more than once in `list`.
fn unique<'a>(findings: &mut Vec<Finding>, list: &str, ids: impl Iterator<Item = &'a str>) {
    // A set remembers what has been seen; the second sighting is the error.
    let mut seen = HashSet::new();
    for id in ids {
        if !seen.insert(id) {
            findings.push(Finding::error(
                format!("{list}[{id}]"),
                "id is used more than once",
            ));
        }
    }
}

/// Checks what each mesh names: its chunk, surface, materials and LOD group.
fn mesh_refs(findings: &mut Vec<Finding>, manifest: &Manifest) {
    // Build id sets once, then look every reference up.
    let chunks: HashSet<&str> = manifest.chunks.iter().map(|c| c.id.as_str()).collect();
    let surfaces: HashSet<&str> = manifest.surfaces.iter().map(|s| s.id.as_str()).collect();
    let materials: HashSet<&str> = manifest.materials.iter().map(|m| m.id.as_str()).collect();
    let groups: HashSet<&str> = manifest.lod_groups.iter().map(|g| g.id.as_str()).collect();
    for mesh in &manifest.meshes {
        let at = |field: &str| format!("meshes[{}].{field}", mesh.id);
        if !chunks.contains(mesh.chunk.as_str()) {
            findings.push(Finding::error(
                at("chunk"),
                format!("no chunk `{}`", mesh.chunk),
            ));
        }
        match (&mesh.surface, mesh.collision) {
            (None, true) => findings.push(Finding::error(
                at("surface"),
                "a collision mesh names its surface",
            )),
            (Some(s), _) if !surfaces.contains(s.as_str()) => {
                findings.push(Finding::error(at("surface"), format!("no surface `{s}`")));
            }
            _ => {}
        }
        for (name, id) in &mesh.materials {
            if !materials.contains(id.as_str()) {
                findings.push(Finding::error(
                    at(&format!("materials.{name}")),
                    format!("no material `{id}`"),
                ));
            }
        }
        if let Some(group) = mesh.lod_group.as_deref().filter(|g| !groups.contains(g)) {
            findings.push(Finding::error(
                at("lod_group"),
                format!("no LOD group `{group}`"),
            ));
        }
        if !mesh.render && !mesh.collision {
            findings.push(Finding::warning(
                at("render"),
                "neither drawn nor collided with",
            ));
        }
    }
}

/// Checks what each instance set names: its chunk and its LOD meshes.
fn instance_refs(findings: &mut Vec<Finding>, manifest: &Manifest) {
    // Same pattern as meshes: id sets, then look-ups.
    let chunks: HashSet<&str> = manifest.chunks.iter().map(|c| c.id.as_str()).collect();
    let meshes: HashSet<&str> = manifest.meshes.iter().map(|m| m.id.as_str()).collect();
    for set in &manifest.instances {
        if !chunks.contains(set.chunk.as_str()) {
            findings.push(Finding::error(
                format!("instances[{}].chunk", set.id),
                format!("no chunk `{}`", set.chunk),
            ));
        }
        for mesh in set
            .mesh_lods
            .iter()
            .filter(|m| !meshes.contains(m.as_str()))
        {
            findings.push(Finding::error(
                format!("instances[{}].mesh_lods", set.id),
                format!("no mesh `{mesh}`"),
            ));
        }
    }
}

/// Reports a named file that is in the wrong folder or missing.
fn file_ref(
    findings: &mut Vec<Finding>,
    at: &str,
    path: &str,
    dir: &str,
    files: &dyn PackageFiles,
) {
    // The folder is part of the path rule; existence is asked of the package.
    if path
        .strip_prefix(dir)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_none()
    {
        findings.push(Finding::error(at, format!("`{path}` must be in {dir}/")));
    } else if files.len(path).is_none() {
        findings.push(Finding::error(
            at,
            format!("`{path}` is not in the package"),
        ));
    }
}

/// A file the manifest names: where it is named, its path, and the folder it belongs in.
pub type NamedFile<'a> = (String, &'a str, &'static str);

/// Every file the manifest names, in manifest order.
#[must_use]
pub fn named_files(manifest: &Manifest) -> Vec<NamedFile<'_>> {
    // Drawn content first, then the ground.
    let mut named = content_files(manifest);
    named.extend(ground_files(manifest));
    named
}

/// Files named by materials, meshes, instances and the sky.
fn content_files(manifest: &Manifest) -> Vec<NamedFile<'_>> {
    // One entry per path field, labelled with the field that names it.
    let mut named = Vec::new();
    for m in &manifest.materials {
        for (slot, path) in &m.maps {
            named.push((
                format!("materials[{}].maps.{}", m.id, slot.name()),
                path.as_str(),
                "textures",
            ));
        }
    }
    for mesh in &manifest.meshes {
        named.push((
            format!("meshes[{}].file", mesh.id),
            mesh.file.as_str(),
            "meshes",
        ));
    }
    for set in &manifest.instances {
        named.push((
            format!("instances[{}].file", set.id),
            set.file.as_str(),
            "instances",
        ));
        if let Some(path) = &set.impostor {
            named.push((
                format!("instances[{}].impostor", set.id),
                path.as_str(),
                "impostors",
            ));
        }
    }
    if let Some(path) = &manifest.lighting.sky.hdri {
        named.push(("lighting.sky.hdri".into(), path.as_str(), "textures"));
    }
    named
}

/// Files named by the terrain and the grass maps (in `maps/`) and the road surface grid.
fn ground_files(manifest: &Manifest) -> Vec<NamedFile<'_>> {
    // Optional parts add nothing when absent.
    let mut fields: Vec<(&str, &String)> = Vec::new();
    if let Some(t) = &manifest.terrain {
        fields.extend([
            ("terrain.height", &t.height),
            ("terrain.material_map", &t.material_map),
        ]);
        fields.extend(t.color_map.iter().map(|p| ("terrain.color_map", p)));
        fields.extend(t.hole_map.iter().map(|p| ("terrain.hole_map", p)));
    }
    if let Some(g) = manifest.vegetation.as_ref().and_then(|v| v.grass.as_ref()) {
        fields.extend([
            ("vegetation.grass.density_map", &g.density_map),
            ("vegetation.grass.height_map", &g.height_map),
            ("vegetation.grass.color_map", &g.color_map),
        ]);
    }
    let mut named: Vec<NamedFile<'_>> = fields
        .into_iter()
        .map(|(at, path)| (at.to_string(), path.as_str(), "maps"))
        .collect();
    // The road surface grid is the one file that lives in physics/.
    if let Some(road) = &manifest.road_surface {
        named.push(("road_surface.file".into(), road.file.as_str(), "physics"));
    }
    named
}

/// The set of package paths the manifest names, for spotting files nobody uses.
#[must_use]
pub fn referenced_paths(manifest: &Manifest) -> BTreeSet<String> {
    // Just the paths from `named_files`.
    named_files(manifest)
        .into_iter()
        .map(|(_, path, _)| path.to_string())
        .collect()
}

#[cfg(test)]
#[path = "refs_tests.rs"]
mod tests;
