//! Reads a built track folder back and checks what AC needs from it.

use super::error::ExportError;
use super::files::TrackFiles;
use super::paths::{FAST_LANE, IMAGES, KN5_EXTENSION, PIT_LANE, REQUIRED_FILES, SURFACES_INI};
use crate::acdata::read_fast_lane;
use crate::kn5::{NodeKind, read_kn5};
use crate::scene::{Surface, WALL_KEY};
use crate::texture::{decode_dds, decode_png};

/// Dummies every track needs.
const REQUIRED_DUMMIES: [&str; 3] = ["AC_START_0", "AC_PIT_0", "AC_HOTLAP_START_0"];
/// The lap gate a circuit is timed by.
const LAP_GATE: [&str; 2] = ["AC_TIME_0_L", "AC_TIME_0_R"];
/// The start and finish gates a point-to-point track is timed by instead (T-071).
const AB_GATES: [&str; 4] = [
    "AC_AB_START_L",
    "AC_AB_START_R",
    "AC_AB_FINISH_L",
    "AC_AB_FINISH_R",
];
/// A failed check.
fn fail(what: impl Into<String>) -> ExportError {
    ExportError::Verify(what.into())
}

/// The surface key of a collision mesh name such as `01ROAD1`, if it has one.
fn collision_key(name: &str) -> Option<&str> {
    // Leading digits are the sector, trailing digits the mesh number.
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let key = rest.trim_end_matches(|c: char| c.is_ascii_digit());
    (rest.len() < name.len() && !key.is_empty()).then_some(key)
}

/// Checks the `.kn5`: textures decode, dummies exist, and every ground mesh has a known
/// surface (walls use AC's built-in `WALL`).
fn check_kn5(bytes: &[u8]) -> Result<(), ExportError> {
    // Reading also enforces vertex limits and index ranges.
    let kn5 = read_kn5(bytes)?;
    for texture in &kn5.textures {
        decode_dds(&texture.data).map_err(|e| fail(format!("texture {}: {e}", texture.name)))?;
    }
    let nodes = kn5.root.walk();
    let has = |name: &str| {
        nodes
            .iter()
            .any(|n| n.name == name && matches!(n.kind, NodeKind::Dummy { .. }))
    };
    // A track is timed by a lap gate, or from A to B; check whichever it has started on.
    let timing: &[&str] = if has(AB_GATES[0]) {
        &AB_GATES
    } else {
        &LAP_GATE
    };
    if let Some(name) = REQUIRED_DUMMIES.iter().chain(timing).find(|n| !has(n)) {
        return Err(fail(format!("missing dummy {name}")));
    }
    let known: Vec<&str> = Surface::ALL.iter().map(|s| s.key()).collect();
    let mut ground = 0;
    for node in nodes.iter().filter(|n| matches!(n.kind, NodeKind::Mesh(_))) {
        if let Some(key) = collision_key(&node.name) {
            // Walls (T-022) use AC's built-in WALL surface and are not ground.
            if key == WALL_KEY {
                continue;
            }
            if !known.contains(&key) {
                return Err(fail(format!(
                    "mesh {} has unknown surface {key}",
                    node.name
                )));
            }
            ground += 1;
        }
    }
    if ground == 0 {
        return Err(fail("no ground meshes"));
    }
    Ok(())
}

/// Reads the folder back and checks it is complete and consistent.
///
/// # Errors
/// [`ExportError::Verify`] naming the first problem, or the error from reading a file.
pub fn verify(files: &TrackFiles) -> Result<(), ExportError> {
    for path in REQUIRED_FILES {
        if files.get(path).is_none_or(<[u8]>::is_empty) {
            return Err(fail(format!("missing or empty {path}")));
        }
    }
    let kn5_path = format!("{}.{KN5_EXTENSION}", files.id);
    let kn5 = files
        .get(&kn5_path)
        .ok_or_else(|| fail(format!("missing {kn5_path}")))?;
    check_kn5(kn5)?;
    let surfaces = String::from_utf8_lossy(files.get(SURFACES_INI).unwrap_or_default());
    for surface in Surface::ALL {
        // Whole-line match, so `KEY=ROADSIDE` does not stand in for `KEY=ROAD`.
        let wanted = format!("KEY={}", surface.key());
        if !surfaces.lines().any(|line| line.trim() == wanted) {
            return Err(fail(format!("surfaces.ini lacks {}", surface.key())));
        }
    }
    read_fast_lane(files.get(FAST_LANE).unwrap_or_default())?;
    // The pit lane's line is optional, but when written it must read back.
    if let Some(bytes) = files.get(PIT_LANE) {
        read_fast_lane(bytes)?;
    }
    for path in IMAGES {
        decode_png(files.get(path).unwrap_or_default())
            .map_err(|e| fail(format!("{path}: {e}")))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
