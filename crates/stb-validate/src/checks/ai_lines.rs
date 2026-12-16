//! `ai/fast_lane.ai` is a sane closed loop whose length matches the track (on a
//! point-to-point track, an open line from start to finish, T-071), and
//! `ai/pit_lane.ai`, when present, is a sane open line that leaves and rejoins it.

use stb_core::acdata::AiPoint;

use super::{UI_LENGTH, is_point_to_point, json_number};
use crate::check::{Check, Finding};
use crate::geometry::{ground_distance, nearest};
use crate::track::{FAST_LANE, LoadError, PIT_LANE, TrackFolder};

/// Fewest points a usable line has.
pub const MIN_POINTS: usize = 10;
/// Longest gap between neighbouring points, metres (Mugello's longest is 4.8 m; we write 2 m).
pub const MAX_STEP_M: f64 = 25.0;
/// How far the line's lap length may differ from `ui_track.json`'s, as a fraction
/// (Mugello's line is 5,198 m against 5,245 m declared: 0.9%).
pub const LENGTH_TOLERANCE: f64 = 0.05;
/// Furthest a pit lane end may be from the fast lane, metres (Mugello's: 0.3 m and 1.6 m).
pub const MAX_PIT_JOIN_M: f64 = 15.0;
/// Distance the first point should report, metres.
const START_DISTANCE_M: f32 = 0.0;
/// How far the first point's distance may stray from zero, metres.
const START_DISTANCE_TOLERANCE_M: f32 = 1.0;

/// Checks the AI lines.
pub struct AiLines;

impl Check for AiLines {
    fn id(&self) -> &'static str {
        "ai-lines"
    }

    fn description(&self) -> &'static str {
        "fast_lane.ai is a closed loop (open on a point-to-point track) matching the track length; pit_lane.ai joins it"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // A missing fast lane is the structure check's; a missing pit lane the time-attack check's.
        let mut out = Vec::new();
        match track.fast_lane() {
            Ok(line) => {
                if shape(FAST_LANE, line, &mut out) {
                    if is_point_to_point(track) {
                        let last = &line[line.len() - 1];
                        length_matches(track, f64::from(last.distance), &mut out);
                    } else {
                        closed_loop(track, line, &mut out);
                    }
                }
            }
            Err(LoadError::Missing) => {}
            Err(e) => out.push(Finding::error(FAST_LANE, e.to_string())),
        }
        match track.pit_lane() {
            Ok(pit) => {
                if shape(PIT_LANE, pit, &mut out)
                    && let Ok(line) = track.fast_lane()
                {
                    joins(pit, line, &mut out);
                }
            }
            Err(LoadError::Missing) => {}
            Err(e) => out.push(Finding::error(PIT_LANE, e.to_string())),
        }
        out
    }
}

/// Whether every value of the point that the checks use is finite.
fn finite(p: &AiPoint) -> bool {
    [p.position.x, p.position.y, p.position.z]
        .iter()
        .all(|v| v.is_finite())
        && [p.distance, p.speed, p.left, p.right]
            .iter()
            .all(|v| v.is_finite())
}

/// The longest ground distance between neighbouring points, metres.
fn largest_step(line: &[AiPoint]) -> f64 {
    line.windows(2)
        .map(|w| ground_distance(w[0].position, w[1].position))
        .fold(0.0, f64::max)
}

/// Checks point count, finite values, distances and spacing. Returns whether the line is usable.
fn shape(file: &str, line: &[AiPoint], out: &mut Vec<Finding>) -> bool {
    let before = out.len();
    if line.len() < MIN_POINTS {
        out.push(Finding::error(
            file,
            format!(
                "has {} points; at least {MIN_POINTS} are needed",
                line.len()
            ),
        ));
        return false;
    }
    if let Some(i) = line.iter().position(|p| !finite(p)) {
        out.push(Finding::error(
            file,
            format!("point {i} has a NaN or infinite value"),
        ));
    }
    if (line[0].distance - START_DISTANCE_M).abs() > START_DISTANCE_TOLERANCE_M {
        out.push(Finding::warning(
            file,
            format!("starts at distance {} m, not 0", line[0].distance),
        ));
    }
    if let Some(i) = line.windows(2).position(|w| w[1].distance <= w[0].distance) {
        out.push(Finding::error(
            file,
            format!("distance does not increase after point {i}"),
        ));
    }
    let step = largest_step(line);
    if step > MAX_STEP_M {
        out.push(Finding::error(
            file,
            format!("has a {step:.0} m gap between points (limit {MAX_STEP_M} m)"),
        ));
    }
    // Pit lanes carry no edges (Mugello's are all zero); the fast lane needs them.
    if file == FAST_LANE && line.iter().all(|p| p.left <= 0.0 && p.right <= 0.0) {
        out.push(Finding::warning(file, "track edge distances are all zero"));
    }
    out[before..]
        .iter()
        .all(|f| f.severity != crate::check::Severity::Error)
}

/// Checks the fast lane closes on itself and its lap matches `ui_track.json`.
fn closed_loop(track: &TrackFolder, line: &[AiPoint], out: &mut Vec<Finding>) {
    let (first, last) = (&line[0], &line[line.len() - 1]);
    let gap = ground_distance(first.position, last.position);
    if gap > MAX_STEP_M {
        out.push(Finding::error(
            FAST_LANE,
            format!("is not a closed loop: its ends are {gap:.0} m apart"),
        ));
        return;
    }
    length_matches(track, f64::from(last.distance) + gap, out);
}

/// Checks the fast lane's length, `lap` metres (to its end on a point-to-point track),
/// matches `ui_track.json`'s within [`LENGTH_TOLERANCE`].
fn length_matches(track: &TrackFolder, lap: f64, out: &mut Vec<Finding>) {
    let declared = track
        .ui()
        .as_ref()
        .ok()
        .and_then(|ui| ui.get(UI_LENGTH))
        .and_then(json_number);
    if let Some(declared) = declared.filter(|d| *d > 0.0)
        && ((lap - declared) / declared).abs() > LENGTH_TOLERANCE
    {
        out.push(Finding::error(
            FAST_LANE,
            format!(
                "measures {lap:.0} m but ui_track.json says {declared:.0} m (tolerance {:.0}%)",
                LENGTH_TOLERANCE * 100.0
            ),
        ));
    }
}

/// Checks both ends of the pit lane are on the fast lane.
fn joins(pit: &[AiPoint], line: &[AiPoint], out: &mut Vec<Finding>) {
    for (end, point) in [("start", &pit[0]), ("end", &pit[pit.len() - 1])] {
        if let Some((_, offset)) = nearest(line, point.position)
            && offset > MAX_PIT_JOIN_M
        {
            out.push(Finding::error(
                PIT_LANE,
                format!("{end} is {offset:.0} m from the fast lane (limit {MAX_PIT_JOIN_M} m)"),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
