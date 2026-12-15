//! Auto-close (T-014, TRK-12): the elements that join any open layout's end back to
//! its start, so a track whose ends are far apart can still become a circuit.
//!
//! The user's elements are never changed. The closing elements are ordinary corners
//! and a straight appended at the open end, so they can be edited like any other.
//! Medium corners are tried first, then gentler and tighter ones; at each speed the
//! shortest path that really closes when the whole layout is built wins.
//!
//! The caller can ask for a straight of its own length to lead the closing elements,
//! for example so a track with no long straight gets room for the start grid.

use super::build::{Layout, build_layout};
use super::close_path::{CornerStyle, closing_paths, relative_pose};
use super::defaults::DEFAULT_TIGHTNESS;
use super::defaults::MIN_STRAIGHT_LENGTH_M;
use super::place::exit_width_m;
use super::spec::{ElementSpec, Pose, StraightSpec, TrackSpec};

/// Closing corners that turn less than this, degrees, are left out when the loop still
/// closes without them: a corner of a few degrees is an artefact that would only collect
/// a default kerb (B-03).
pub const MIN_CLOSING_CORNER_DEG: f64 = 10.0;

/// Corner speeds tried for the closing corners, in order: medium first (the editor's
/// default for a new corner), then fast and slow, then the extremes.
pub const CLOSING_TIGHTNESS: [f64; 5] = [DEFAULT_TIGHTNESS, 0.25, 0.75, 0.0, 1.0];

/// The elements to append to `spec` so it closes into a circuit, in driving order.
///
/// `layout` is `spec` built. When `lead_m` is at least the shortest straight, the
/// closing elements start with a straight that long. Returns an empty list when the
/// ends already meet closely enough to close as they are, and `None` when no path of
/// up to two corners closes it (for example when the closing elements would make the
/// layout too long).
#[must_use]
pub fn closing_elements(
    spec: &TrackSpec,
    layout: &Layout,
    lead_m: f64,
) -> Option<Vec<ElementSpec>> {
    // Ends that already line up need nothing more.
    if layout.closed || layout.loop_gap().can_close() {
        return Some(Vec::new());
    }
    // A new element starts at the last one's exit width (TRK-8).
    let width_m = spec.elements.last().map(exit_width_m)?;
    let lead = lead_straight(width_m, lead_m);
    // Plan from where the open end (and any lead straight) finishes, as seen from there, to the start.
    let end = layout.samples[layout.samples.len() - 1].pose;
    let from = ahead(end, if lead.is_some() { lead_m } else { 0.0 });
    let target = relative_pose(from, layout.samples[0].pose);
    CLOSING_TIGHTNESS.iter().find_map(|&tightness| {
        let style = CornerStyle { tightness, width_m };
        closing_paths(target, style)
            .into_iter()
            .map(|path| {
                lead.iter()
                    .cloned()
                    .chain(path.elements)
                    .collect::<Vec<_>>()
            })
            // Prefer the path without slivers when it closes as well.
            .find_map(|elements| {
                let trimmed = without_slivers(&elements);
                [trimmed, elements]
                    .into_iter()
                    .find(|candidate| closes(spec, candidate))
            })
    })
}

/// `elements` without the corners that turn under [`MIN_CLOSING_CORNER_DEG`].
fn without_slivers(elements: &[ElementSpec]) -> Vec<ElementSpec> {
    elements
        .iter()
        .filter(|e| !matches!(e, ElementSpec::Corner(c) if c.turn_deg < MIN_CLOSING_CORNER_DEG))
        .cloned()
        .collect()
}

/// The straight leading the closing elements, if `lead_m` is long enough to be one.
fn lead_straight(width_m: f64, lead_m: f64) -> Option<ElementSpec> {
    (lead_m >= MIN_STRAIGHT_LENGTH_M).then_some(ElementSpec::Straight(StraightSpec {
        width_m,
        length_m: Some(lead_m),
    }))
}

/// The pose `distance_m` straight ahead of `pose`.
fn ahead(pose: Pose, distance_m: f64) -> Pose {
    let (sin, cos) = pose.heading.sin_cos();
    Pose {
        x: pose.x + distance_m * cos,
        y: pose.y + distance_m * sin,
        ..pose
    }
}

/// Whether `spec` with `elements` appended builds as a closed circuit.
fn closes(spec: &TrackSpec, elements: &[ElementSpec]) -> bool {
    let mut trial = spec.clone();
    trial.elements.extend_from_slice(elements);
    trial.closed = true;
    build_layout(&trial).is_ok_and(|layout| layout.closed)
}

#[cfg(test)]
mod tests;
