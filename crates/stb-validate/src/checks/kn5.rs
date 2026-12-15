//! Every `.kn5` the track loads reads back cleanly, its materials only sample
//! embedded textures, and its meshes have finite vertices.

use stb_core::kn5::{Kn5, NodeKind};

use super::parsed_kn5s;
use crate::check::{Check, Finding};
use crate::track::{LoadError, TrackFolder};

/// Checks each model parses and is internally consistent.
pub struct Kn5Read;

impl Check for Kn5Read {
    fn id(&self) -> &'static str {
        "kn5"
    }

    fn description(&self) -> &'static str {
        "every listed .kn5 reads back cleanly with finite vertices and embedded textures"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Parse failures first (a missing file is the structure check's), then each parsed model.
        let mut out = Vec::new();
        for model in track.kn5s() {
            if let Err(e) = &model.kn5
                && *e != LoadError::Missing
            {
                out.push(Finding::error(&model.file, e.to_string()));
            }
        }
        for (file, kn5) in parsed_kn5s(track) {
            samplers(file, kn5, &mut out);
            meshes(file, kn5, &mut out);
        }
        out
    }
}

/// Warns about samplers that name a texture the file does not embed (AC draws them blank).
fn samplers(file: &str, kn5: &Kn5, out: &mut Vec<Finding>) {
    for material in &kn5.materials {
        for sampler in &material.samplers {
            if !kn5.textures.iter().any(|t| t.name == sampler.texture) {
                out.push(Finding::warning(
                    file,
                    format!(
                        "material {} samples {}, which is not embedded",
                        material.name, sampler.texture
                    ),
                ));
            }
        }
    }
}

/// Reports meshes with non-finite vertices, and a model with no meshes at all.
fn meshes(file: &str, kn5: &Kn5, out: &mut Vec<Finding>) {
    let mut count = 0;
    for node in kn5.root.walk() {
        let NodeKind::Mesh(mesh) = &node.kind else {
            continue;
        };
        count += 1;
        // NaN or infinite positions break physics and culling.
        let finite = mesh.vertices.iter().all(|v| {
            v.position
                .iter()
                .chain(&v.normal)
                .chain(&v.uv)
                .all(|x| x.is_finite())
        });
        if !finite {
            out.push(Finding::error(
                file,
                format!("mesh {} has a NaN or infinite vertex", node.name),
            ));
        }
    }
    if count == 0 {
        out.push(Finding::warning(file, "has no meshes"));
    }
}

#[cfg(test)]
mod tests;
