//! What the exported `.kn5` says that the layout does not: where the grid slots, pit
//! boxes, hotlap start and timing gates stand, and which meshes are physics. They are
//! read back from the file the exporter wrote, so they are exactly what the sim loads.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::numbers::{DIRECTION_DIGITS, POSITION_DIGITS, vec3};
use crate::editor::BuiltTrack;
use crate::export::ExportError;
use crate::kn5::{Kn5, NodeKind, read_kn5};

/// Prefix of the grid slots' dummies (`AC_START_0`).
const SLOT_PREFIX: &str = "AC_START_";
/// Prefix of the pit boxes' dummies (`AC_PIT_0`).
const BOX_PREFIX: &str = "AC_PIT_";
/// Name of the hotlap start's dummy.
const HOTLAP_NAME: &str = "AC_HOTLAP_START_0";
/// Prefix of a timing gate's dummies (`AC_TIME_0_L` and `AC_TIME_0_R`).
const TIME_PREFIX: &str = "AC_TIME_";
/// The names that mark a physics mesh: digits, then letters or dashes.
pub const PHYSICS_PATTERN: &str = "^[0-9]+[A-Z-]+";
/// Index in a row-major matrix where the translation (position) starts.
const TRANSLATION: usize = 12;
/// Index in a row-major matrix where the z row (forward) starts.
const FORWARD: usize = 8;

/// The exported track's `.kn5`, read back.
///
/// # Errors
/// [`ExportError::Verify`] when the folder has no `.kn5`; [`ExportError::Kn5`] when it
/// cannot be read.
pub fn read_track_kn5(built: &BuiltTrack) -> Result<Kn5, ExportError> {
    let path = format!("{}.kn5", built.files.id);
    let bytes = built
        .files
        .get(&path)
        .ok_or_else(|| ExportError::Verify(format!("{path} is missing")))?;
    Ok(read_kn5(bytes)?)
}

/// Every transform in the file, by name, as its row-major matrix.
fn dummies(kn5: &Kn5) -> BTreeMap<String, [f32; 16]> {
    kn5.root
        .walk()
        .into_iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Dummy { matrix } => Some((node.name.clone(), *matrix)),
            NodeKind::Mesh(_) => None,
        })
        .collect()
}

/// A matrix's translation and forward (its z row) as a triple each.
fn row(matrix: &[f32; 16], at: usize, digits: i32) -> Value {
    let v = |i: usize| f64::from(matrix[at + i]);
    vec3([v(0), v(1), v(2)], digits)
}

/// A marker: the dummy's name, where it stands and which way it faces.
fn marker(name: &str, matrix: &[f32; 16]) -> Value {
    json!({
        "name": name,
        "p": row(matrix, TRANSLATION, POSITION_DIGITS),
        "forward": row(matrix, FORWARD, DIRECTION_DIGITS),
    })
}

/// The markers named `prefix` and a number, in number order.
fn numbered(dummies: &BTreeMap<String, [f32; 16]>, prefix: &str) -> Vec<Value> {
    let mut found: Vec<(usize, Value)> = dummies
        .iter()
        .filter_map(|(name, m)| {
            let index = name.strip_prefix(prefix)?.parse::<usize>().ok()?;
            Some((index, marker(name, m)))
        })
        .collect();
    found.sort_by_key(|(index, _)| *index);
    found.into_iter().map(|(_, m)| m).collect()
}

/// The grid: its slots, and the hotlap start when there is one.
#[must_use]
pub fn grid(kn5: &Kn5) -> Value {
    let all = dummies(kn5);
    let mut out = json!({"slots": numbered(&all, SLOT_PREFIX)});
    if let Some(m) = all.get(HOTLAP_NAME) {
        out["hotlapStart"] = marker(HOTLAP_NAME, m);
    }
    out
}

/// The pit boxes, in box order.
#[must_use]
pub fn pit_boxes(kn5: &Kn5) -> Vec<Value> {
    numbered(&dummies(kn5), BOX_PREFIX)
}

/// The timing gates: each one's left and right ends, from gate 0 (the start line).
/// `ids` names the sector lines, which are gates 1 onward.
#[must_use]
pub fn timing(kn5: &Kn5, ids: &[String]) -> Value {
    let all = dummies(kn5);
    let mut gates = Vec::new();
    // A gate exists while both its ends do.
    while let (Some(l), Some(r)) = (
        all.get(&format!("{TIME_PREFIX}{}_L", gates.len())),
        all.get(&format!("{TIME_PREFIX}{}_R", gates.len())),
    ) {
        let mut gate = json!({
            "index": gates.len(),
            "left": row(l, TRANSLATION, POSITION_DIGITS),
            "right": row(r, TRANSLATION, POSITION_DIGITS),
        });
        // Sector lines are gates 1 onward.
        if let Some(id) = gates.len().checked_sub(1).and_then(|i| ids.get(i)) {
            gate["id"] = json!(id);
        }
        gates.push(gate);
    }
    json!({"gates": gates})
}

/// Whether `name` is a physics mesh name: digits, then letters or dashes.
#[must_use]
pub fn is_physics_name(name: &str) -> bool {
    // The pattern is `^[0-9]+[A-Z-]+`: at least one digit, then at least one of A-Z or dash.
    let digits = name.chars().take_while(char::is_ascii_digit).count();
    let rest = &name[digits..];
    digits > 0
        && rest
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_uppercase() || c == '-')
}

/// Every mesh in the file with its vertex count and whether it is physics.
#[must_use]
pub fn meshes(kn5: &Kn5) -> Vec<Value> {
    kn5.root
        .walk()
        .into_iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Mesh(mesh) => Some(json!({
                "name": node.name,
                "vertices": mesh.vertices.len(),
                "physics": is_physics_name(&node.name),
            })),
            NodeKind::Dummy { .. } => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
