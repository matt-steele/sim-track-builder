//! No mesh holds more vertices than 16-bit indices can address.

use stb_core::kn5::{Kn5, Kn5Error, MAX_MESH_VERTICES, NodeKind};

use super::parsed_kn5s;
use crate::check::{Check, Finding};
use crate::track::{LoadError, TrackFolder};

/// Checks every mesh is within [`MAX_MESH_VERTICES`].
pub struct VertexLimit;

impl Check for VertexLimit {
    fn id(&self) -> &'static str {
        "vertex-limit"
    }

    fn description(&self) -> &'static str {
        "no mesh has more than 65,535 vertices"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // The reader stops at the first oversized mesh, so that error is reported here by name.
        let mut out = Vec::new();
        for model in track.kn5s() {
            if let Err(LoadError::Kn5(Kn5Error::TooManyVertices(mesh))) = &model.kn5 {
                out.push(over_limit(&model.file, mesh, None));
            }
        }
        // Files that did parse are checked too, in case the reader's limit ever changes.
        for (file, kn5) in parsed_kn5s(track) {
            for (mesh, count) in oversized(kn5) {
                out.push(over_limit(file, mesh, Some(count)));
            }
        }
        out
    }
}

/// Each mesh over the limit, with its vertex count.
fn oversized(kn5: &Kn5) -> Vec<(&str, usize)> {
    kn5.root
        .walk()
        .into_iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Mesh(mesh) if mesh.vertices.len() > MAX_MESH_VERTICES => {
                Some((node.name.as_str(), mesh.vertices.len()))
            }
            _ => None,
        })
        .collect()
}

/// The finding for an oversized mesh, with its count when known.
fn over_limit(file: &str, mesh: &str, count: Option<usize>) -> Finding {
    let count = count.map_or_else(|| "over".to_owned(), |n| n.to_string());
    Finding::error(
        file,
        format!("mesh {mesh} has {count} vertices; the limit is {MAX_MESH_VERTICES}, so split it"),
    )
}

#[cfg(test)]
mod tests;
