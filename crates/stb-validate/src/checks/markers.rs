//! The gameplay dummies exist and sit sanely: grid slots, pit boxes, hotlap
//! start and timing gates, placed on or beside the AI line and facing along it.

mod names;

use stb_core::acdata::AiPoint;

use super::{UI_PITBOXES, json_number, parsed_kn5s};
use crate::check::{Check, Finding};
use crate::geometry::{Placed, crosses_line, ground_distance, nearest, placed_dummies};
use crate::track::TrackFolder;
pub use names::{GATE_PREFIX, HOTLAP, PIT_PREFIX, REQUIRED, START_PREFIX, numbered};

/// Furthest a grid slot or the hotlap start may be from the AI line on the ground, metres.
/// Mugello's grid is at most 4.4 m off its line.
pub const MAX_GRID_OFFSET_M: f64 = 20.0;
/// Furthest a pit box may be from the AI lines on the ground, metres (Mugello: 7 m from its pit
/// lane; our oval, which has no pit lane yet: 17 m from the fast lane).
pub const MAX_PIT_OFFSET_M: f64 = 40.0;
/// Most a grid slot may sit above or below the nearest AI point, metres.
pub const MAX_HEIGHT_OFFSET_M: f64 = 3.0;
/// Smallest cosine between a slot's heading and the line's direction (about 45 degrees).
pub const MIN_HEADING_COS: f64 = 0.7;
/// Widest believable timing gate, metres (Mugello's start gate spans 42 m including the pit lane).
pub const MAX_GATE_WIDTH_M: f64 = 150.0;

/// Checks the AC gameplay dummies.
pub struct Markers;

impl Check for Markers {
    fn id(&self) -> &'static str {
        "markers"
    }

    fn description(&self) -> &'static str {
        "AC_START, AC_PIT, AC_HOTLAP_START and AC_TIME dummies exist and sit on or beside the AI line"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Without every model parsed, a "missing" marker might just be in the broken file.
        let models = track.kn5s();
        if models.is_empty() || models.iter().any(|m| m.kn5.is_err()) {
            return Vec::new();
        }
        let file = models.first().map_or_else(String::new, |m| m.file.clone());
        let dummies: Vec<Placed> = parsed_kn5s(track)
            .flat_map(|(_, k)| placed_dummies(&k.root))
            .collect();
        let mut out = names::check(&file, &dummies, pitboxes(track));
        if let Ok(line) = track.fast_lane() {
            let pit = track.pit_lane().as_ref().ok();
            placement(&file, &dummies, line, pit.map(Vec::as_slice), &mut out);
        }
        out
    }
}

/// The pit box count `ui_track.json` declares, if readable.
fn pitboxes(track: &TrackFolder) -> Option<usize> {
    let value = track
        .ui()
        .as_ref()
        .ok()?
        .get(UI_PITBOXES)
        .and_then(json_number)?;
    (value >= 0.0 && value.fract() == 0.0).then_some(value as usize)
}

/// Checks positions and headings against the AI lines.
fn placement(
    file: &str,
    dummies: &[Placed],
    line: &[AiPoint],
    pit: Option<&[AiPoint]>,
    out: &mut Vec<Finding>,
) {
    for d in dummies {
        if d.name == HOTLAP || numbered(&d.name, START_PREFIX).is_some() {
            grid_slot(file, d, line, out);
        } else if numbered(&d.name, PIT_PREFIX).is_some() {
            // Pits sit on the pit lane, or beside the main line when there is none.
            let lines = [Some(line), pit].into_iter().flatten();
            let offset = lines
                .filter_map(|l| nearest(l, d.position))
                .map(|n| n.1)
                .fold(f64::INFINITY, f64::min);
            if offset > MAX_PIT_OFFSET_M {
                out.push(Finding::error(
                    file,
                    format!(
                        "{} is {offset:.0} m from the AI lines (limit {MAX_PIT_OFFSET_M} m)",
                        d.name
                    ),
                ));
            }
        }
    }
    gates(file, dummies, line, out);
}

/// Checks a grid slot (or the hotlap start) is on the line, at its height, facing along it.
fn grid_slot(file: &str, d: &Placed, line: &[AiPoint], out: &mut Vec<Finding>) {
    let Some((index, offset)) = nearest(line, d.position) else {
        return;
    };
    let point = &line[index];
    if offset > MAX_GRID_OFFSET_M {
        out.push(Finding::error(
            file,
            format!(
                "{} is {offset:.0} m from the AI line (limit {MAX_GRID_OFFSET_M} m)",
                d.name
            ),
        ));
        return;
    }
    let rise = d.position.y - point.position.y;
    if rise.abs() > MAX_HEIGHT_OFFSET_M {
        out.push(Finding::error(
            file,
            format!(
                "{} is {rise:.1} m above the road (limit {MAX_HEIGHT_OFFSET_M} m)",
                d.name
            ),
        ));
    }
    // Compare headings on the ground only.
    let heading = stb_core::math::Vec3::new(d.forward.x, 0.0, d.forward.z).normalized();
    let along = stb_core::math::Vec3::new(point.forward.x, 0.0, point.forward.z).normalized();
    if heading.dot(along) < MIN_HEADING_COS {
        out.push(Finding::error(
            file,
            format!("{} does not face the direction of travel", d.name),
        ));
    }
}

/// Checks each timing gate's two ends straddle the AI line.
fn gates(file: &str, dummies: &[Placed], line: &[AiPoint], out: &mut Vec<Finding>) {
    let find = |name: String| dummies.iter().find(|d| d.name == name);
    for gate in 0.. {
        let (Some(l), Some(r)) = (
            find(format!("{GATE_PREFIX}{gate}_L")),
            find(format!("{GATE_PREFIX}{gate}_R")),
        ) else {
            break;
        };
        let width = ground_distance(l.position, r.position);
        if width > MAX_GATE_WIDTH_M {
            out.push(Finding::error(
                file,
                format!("timing gate {gate} is {width:.0} m wide (limit {MAX_GATE_WIDTH_M} m)"),
            ));
        } else if !crosses_line(l.position, r.position, line, true) {
            out.push(Finding::error(
                file,
                format!("timing gate {gate} does not cross the AI line"),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
