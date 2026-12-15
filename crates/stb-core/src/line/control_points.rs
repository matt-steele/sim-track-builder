//! Places the entry, apex and exit points of the default widest-arc line (LINE-1, LINE-3, LINE-4).
//!
//! Each point is a centreline distance plus a side from -1 (right usable edge) to +1
//! (left usable edge). Entry and exit sit on the corner's outside, apexes on its inside:
//! outside-inside-outside. A port of the web app's `core/line/control-points.ts`.

use super::contract::HandleKind;
use super::widest_arc::corner_lead;
use crate::layout::{CornerFeature, Layout};

/// One shaping point of the line.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct ControlPoint {
    /// What the point marks.
    pub kind: HandleKind,
    /// Corner it belongs to: the first of its complex for an entry, the last for an exit.
    pub corner_index: usize,
    /// Complex it belongs to (LINE-3). A lone corner is a complex of one.
    pub complex_index: usize,
    /// Centreline distance, metres.
    pub track_s: f64,
    /// -1 = right usable edge, 0 = centreline, +1 = left usable edge.
    pub side: f64,
}

/// Entry and exit never come closer than this to the next point, metres.
const MIN_SPACING_M: f64 = 2.0;
/// Largest extra bend, 1/m, a side-to-side swing may add to the line (a radius of about 6.7 m).
const MAX_SWING_CURVATURE: f64 = 0.15;
/// Peak second derivative of the quintic smootherstep over a unit span.
const SMOOTHERSTEP_PEAK_BEND: f64 = 5.7735;
/// Share of the straight between two corners that one corner's lead may use.
const GAP_SHARE: f64 = 0.5;
/// Corners closer than this many track widths form one complex (LINE-3): the straight between
/// is too short to get back to the outside, so they share one entry and one exit.
pub(super) const COMPLEX_GAP_WIDTHS: f64 = 2.0;

/// A run of corners, as the first and last corner index in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Complex {
    /// First corner.
    pub first: usize,
    /// Last corner.
    pub last: usize,
}

/// Groups neighbouring corners into complexes: runs joined directly or by a straight
/// shorter than [`COMPLEX_GAP_WIDTHS`] track widths.
pub(super) fn corner_complexes(layout: &Layout) -> Vec<Complex> {
    // Walk the corners in order, starting a new complex wherever the straight before a corner is long enough.
    let mut groups: Vec<Complex> = Vec::new();
    for (i, corner) in layout.corners.iter().enumerate() {
        let joins = i.checked_sub(1).is_some_and(|p| {
            let prev = &layout.corners[p];
            let width = 2.0
                * layout
                    .track_at(f64::midpoint(prev.end_s, corner.start_s))
                    .half_width;
            corner.start_s - prev.end_s < COMPLEX_GAP_WIDTHS * width
        });
        match groups.last_mut() {
            Some(group) if joins => group.last = i,
            _ => groups.push(Complex { first: i, last: i }),
        }
    }
    groups
}

/// The lead of one corner: how far before and after it the widest arc reaches the outside.
fn lead_of(layout: &Layout, corner: &CornerFeature, edge_margin_m: f64) -> f64 {
    let turn = (layout.track_at(corner.end_s).pose.heading
        - layout.track_at(corner.start_s).pose.heading)
        .abs();
    let middle = layout.track_at(f64::midpoint(corner.start_s, corner.end_s));
    corner_lead(corner, turn, (middle.half_width - edge_margin_m).max(0.0))
}

/// The outside-inside-outside points of complex `index`: one entry, every apex, one exit.
fn complex_points(
    layout: &Layout,
    groups: &[Complex],
    index: usize,
    margin: f64,
) -> Vec<ControlPoint> {
    // Step 1: the entry follows the first corner and the exit the last.
    let corners = &layout.corners;
    let Complex { first, last } = groups[index];
    let (a, b) = (&corners[first], &corners[last]);
    // Step 2: cap each lead by its share of the straight to the neighbouring complex. At the
    // track's ends there is no cap: the point may sit past the end, cutting the line mid-transition.
    let before = index.checked_sub(1).map_or(f64::INFINITY, |p| {
        GAP_SHARE * (a.start_s - corners[groups[p].last].end_s)
    });
    let after = groups.get(index + 1).map_or(f64::INFINITY, |next| {
        GAP_SHARE * (corners[next.first].start_s - b.end_s)
    });
    // Step 3: outside on entry and exit, inside at every apex of every corner.
    let point = |kind, corner_index, track_s, side| ControlPoint {
        kind,
        corner_index,
        complex_index: index,
        track_s,
        side,
    };
    let entry_s = a.start_s - lead_of(layout, a, margin).min(before);
    let mut points = vec![point(HandleKind::Entry, first, entry_s, -a.side)];
    for (k, corner) in corners[first..=last].iter().enumerate() {
        points.extend(
            corner
                .apex_s
                .iter()
                .map(|&s| point(HandleKind::Apex, first + k, s, corner.side)),
        );
    }
    let exit_s = b.end_s + lead_of(layout, b, margin).min(after);
    points.push(point(HandleKind::Exit, last, exit_s, -b.side));
    points
}

/// Resolves an exit that runs into the next corner's entry.
///
/// Opposite outsides (a chicane) drop both points so the line runs straight from apex to
/// apex. Same outsides merge them into one point halfway between.
fn resolve_crowding(exit: ControlPoint, entry: ControlPoint) -> Vec<ControlPoint> {
    if entry.track_s - exit.track_s >= MIN_SPACING_M {
        vec![exit, entry]
    } else if sign(exit.side) != sign(entry.side) {
        Vec::new()
    } else {
        let track_s = f64::midpoint(exit.track_s, entry.track_s);
        vec![ControlPoint { track_s, ..exit }]
    }
}

/// Shrinks swings too sharp for the space between two points.
///
/// Easing from one side to the other over a span L with a smootherstep bends the line by up
/// to 5.77 × swing / L² (1/m). Where that would exceed [`MAX_SWING_CURVATURE`], both points
/// move toward the centreline, the way a driver straightens a tight chicane.
pub(super) fn limit_swings(
    points: &[ControlPoint],
    usable_at: impl Fn(f64) -> f64,
) -> Vec<ControlPoint> {
    // Step 1: for every span between opposite sides, find how much it must shrink.
    let mut factor = vec![1.0_f64; points.len()];
    for i in 1..points.len() {
        let (a, b) = (&points[i - 1], &points[i]);
        if sign(a.side) == sign(b.side) {
            continue;
        }
        let span = b.track_s - a.track_s;
        let swing = (a.side.abs() + b.side.abs()) * usable_at(a.track_s).min(usable_at(b.track_s));
        let allowed = MAX_SWING_CURVATURE * span * span / SMOOTHERSTEP_PEAK_BEND;
        let f = if swing > allowed {
            allowed / swing
        } else {
            1.0
        };
        // Step 2: each point keeps the strictest factor from either neighbouring span.
        factor[i - 1] = factor[i - 1].min(f);
        factor[i] = factor[i].min(f);
    }
    // Step 3: scale each point's side.
    points
        .iter()
        .zip(factor)
        .map(|(p, f)| ControlPoint {
            side: p.side * f,
            ..p.clone()
        })
        .collect()
}

/// `Math.sign` as a whole number: -1, 0 or +1 (0 for zero, unlike `f64::signum`).
fn sign(v: f64) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// All control points of the default line, in driving order; empty when the track has no corners.
pub(super) fn default_control_points(layout: &Layout, edge_margin_m: f64) -> Vec<ControlPoint> {
    // Step 1: points for each complex on its own.
    let groups = corner_complexes(layout);
    let mut result: Vec<ControlPoint> = Vec::new();
    // Step 2: join complexes, resolving any exit that crowds the next entry.
    for index in 0..groups.len() {
        let mut points = complex_points(layout, &groups, index, edge_margin_m);
        if index > 0
            && let Some(exit) = result.pop()
        {
            let entry = points.remove(0);
            result.extend(resolve_crowding(exit, entry));
        }
        result.extend(points);
    }
    // Step 3: ease off any swing too sharp for its space.
    limit_swings(&result, |s| {
        (layout.track_at(s).half_width - edge_margin_m).max(0.0)
    })
}

#[cfg(test)]
mod tests;
