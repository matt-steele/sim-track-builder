//! The default line: widest-arc placement points on every corner, and the path solver's
//! least-bend line through them (LINE-1, LINE-2). A port of the web app's `core/line/generator.ts`.

use super::RowIndex;
use super::chicanes::smooth_chicanes;
use super::contract::{
    AddedPoint, HandleEdits, HandleKind, LineGenerator, LineHandle, LineInput, RacingLine,
};
use super::control_points::{ControlPoint, default_control_points};
use super::handles::{PlacedHandle, place_handles};
use super::looping::sample_loop;
use super::path_solver::{PathPoint, solve_path};
use super::profile::{side_at, usable_envelope, usable_half_width};
use super::rows::LineRows;
use crate::layout::{Layout, offset_point};

/// Spacing of the B-spline control rows along the centreline, metres.
const CONTROL_STEP_M: f64 = 1.0;
/// Spacing of the output line points, metres.
pub const OUTPUT_STEP_M: f64 = 0.25;
/// Half window of the usable-width envelope, in control rows.
const ENVELOPE_RADIUS: usize = 4;
/// Extra margin that absorbs the spline's small smoothing error, so the line never breaks the margin.
const SMOOTHING_ALLOWANCE_M: f64 = 0.15;
/// Fewest control row steps on any track.
const MIN_ROW_STEPS: usize = 2;

/// A handle before edits: its id, what it marks, and where the default line puts it.
#[derive(Debug, Clone, PartialEq)]
struct DefaultHandle {
    /// Stable id.
    id: String,
    /// What it marks.
    kind: HandleKind,
    /// Corner and complex, `None` for an added point.
    corner: Option<(usize, usize)>,
    /// Centreline distance, metres.
    track_s: f64,
    /// Offset, metres.
    offset_m: f64,
    /// True for a point the user added.
    added: bool,
}

/// The default rows: the widest-arc offset line sampled every metre along the centreline,
/// with the usable half width at each. They place the default points and seed the path solver.
fn build_rows(layout: &Layout, points: &[ControlPoint], margin_m: f64) -> (LineRows, Vec<f64>) {
    // Step 1: choose a spacing that divides the track evenly.
    let total = layout.length_m;
    let count = ((total / CONTROL_STEP_M).ceil() as usize).max(MIN_ROW_STEPS);
    let s = |j: usize| total * j as f64 / count as f64;
    // Step 2: usable half width at every row, smoothed so quick width changes don't pull the line around.
    let raw: Vec<f64> = (0..=count)
        .map(|j| usable_half_width(layout, s(j), margin_m))
        .collect();
    let usable = usable_envelope(&raw, ENVELOPE_RADIUS);
    // Step 3: at each row, offset the centreline sideways by side × usable half width.
    let mut rows = LineRows::zeros(count + 1);
    for (j, half) in usable.iter().enumerate() {
        let offset = side_at(points, s(j)) * half;
        let (x, y) = offset_point(&layout.track_at(s(j)).pose, offset);
        (rows.x[j], rows.y[j], rows.track_s[j], rows.offset[j]) = (x, y, s(j), offset);
    }
    // Step 4: take the least-bend path through every chicane.
    smooth_chicanes(layout, &mut rows, points, &usable);
    (rows, usable)
}

/// One default handle per control point, in driving order, each on the default line's own offset.
fn default_handles(rows: &LineRows, points: &[ControlPoint]) -> Vec<DefaultHandle> {
    // Number apexes within each corner so a double apex gets two distinct ids.
    let index = RowIndex::of(rows);
    let mut apex_count = std::collections::HashMap::<usize, usize>::new();
    points
        .iter()
        .map(|p| {
            let suffix = if p.kind == HandleKind::Apex {
                let n = apex_count.entry(p.corner_index).or_insert(0);
                *n += 1;
                format!("-{}", *n - 1)
            } else {
                String::new()
            };
            DefaultHandle {
                id: format!("c{}-{}{suffix}", p.corner_index, p.kind.name()),
                kind: p.kind,
                corner: Some((p.corner_index, p.complex_index)),
                track_s: p.track_s,
                offset_m: rows.offset[index.nearest(p.track_s)],
                added: false,
            }
        })
        .collect()
}

/// The defaults plus the user's added points in driving order, each held inside the usable width;
/// points off the track are dropped.
fn with_added(
    mut handles: Vec<DefaultHandle>,
    added: &[AddedPoint],
    usable_at: impl Fn(f64) -> f64,
    total_m: f64,
) -> Vec<DefaultHandle> {
    handles.extend(
        added
            .iter()
            .filter(|a| (0.0..=total_m).contains(&a.track_s))
            .map(|a| {
                let usable = usable_at(a.track_s);
                DefaultHandle {
                    id: a.id.clone(),
                    kind: a.kind.unwrap_or(HandleKind::Point),
                    corner: None,
                    track_s: a.track_s,
                    offset_m: a.offset_m.max(-usable).min(usable),
                    added: true,
                }
            }),
    );
    // A stable sort keeps defaults ahead of added points at the same distance, as the web app does.
    handles.sort_by(|a, b| a.track_s.total_cmp(&b.track_s));
    handles
}

/// The line's public handles from the defaults and the same handles after edits.
fn to_handles(defaults: &[DefaultHandle], placed: Vec<PlacedHandle>) -> Vec<LineHandle> {
    defaults
        .iter()
        .zip(placed)
        .map(|(d, h)| LineHandle {
            id: h.id,
            kind: d.kind,
            corner_index: d.corner.map(|c| c.0),
            complex_index: d.corner.map(|c| c.1),
            track_s: h.track_s,
            offset_m: h.offset_m,
            default_track_s: h.default_track_s,
            min_track_s: h.min_track_s,
            max_track_s: h.max_track_s,
            edited: h.edited || d.added,
            added: d.added,
        })
        .collect()
}

/// Places every handle where the user's edits put it.
fn placed_handles(
    input: &LineInput<'_>,
    rows: &LineRows,
    points: &[ControlPoint],
    usable: &[f64],
) -> Vec<LineHandle> {
    let index = RowIndex::of(rows);
    let usable_at = |s: f64| usable[index.nearest(s)];
    let edits: &HandleEdits = input.edits;
    let kept: Vec<_> = default_handles(rows, points)
        .into_iter()
        .filter(|h| !edits.get(&h.id).is_some_and(|e| e.removed))
        .collect();
    let defaults = with_added(kept, input.added, usable_at, input.layout.length_m);
    let seeds: Vec<_> = defaults
        .iter()
        .map(|d| (d.id.clone(), d.track_s, d.offset_m))
        .collect();
    to_handles(
        &defaults,
        place_handles(&seeds, edits, usable_at, input.layout.length_m),
    )
}

/// The widest-arc line generator: outside-inside-outside points on every corner, joined by the
/// minimum-curvature path through them.
#[derive(Debug, Clone, Copy, Default)]
pub struct WidestArcLine;

impl LineGenerator for WidestArcLine {
    /// `"line/widest-arc"`, as in the web app.
    fn id(&self) -> &'static str {
        "line/widest-arc"
    }

    /// What the line does, in one sentence.
    fn description(&self) -> &'static str {
        "Outside-inside-outside placement points on every corner, joined by the minimum-curvature path through them."
    }

    /// Builds the line.
    fn compute(&self, input: &LineInput<'_>) -> RacingLine {
        // Step 1: outside-inside-outside placement points for every corner, on the default rows.
        let margin_m = input.edge_margin_m + SMOOTHING_ALLOWANCE_M;
        let points = default_control_points(input.layout, margin_m);
        let (mut rows, usable) = build_rows(input.layout, &points, margin_m);
        // Step 2: place the points, moved where the user has dragged them (LINE-3, LINE-4).
        let handles = placed_handles(input, &rows, &points, &usable);
        // Step 3: the path solver finds the least-bend path through the points (LINE-2).
        let path: Vec<_> = handles
            .iter()
            .map(|h| PathPoint {
                track_s: h.track_s,
                offset_m: h.offset_m,
            })
            .collect();
        solve_path(input.layout, &mut rows, &usable, &path);
        // Step 4: resample evenly by the line's own length; a circuit's line meets itself (TRK-12).
        let (points, length_m) = if input.layout.closed {
            sample_loop(&rows, OUTPUT_STEP_M)
        } else {
            rows.sample(OUTPUT_STEP_M)
        };
        RacingLine {
            points,
            length_m,
            handles,
        }
    }
}

#[cfg(test)]
mod tests;
